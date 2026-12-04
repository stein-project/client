/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The mixin part of the check before the game opens: what a mod's mixins change in the game, against what the
//! installed Stein Bridge rewrote and against the other mods in the folder. Like the rest of the check, it only warns.
//!
//! - **Rewritten targets**: the Bridge jar carries `steinbridge/rewritten-targets.json`, the game methods it rewrote
//!   (`kind`): `gfx` (Stein GFX draws it: a mixin there does not show), `body` (the Bridge replaced the body: only
//!   its start and end are still the game's) and `redirect` (calls to it go through the Bridge, everywhere or, with
//!   `in`, only inside the methods listed). A mixin that injects into one of them, or at a call to one of them, is
//!   flagged with what to use instead (`use`). Any injection point on LWJGL (`org/lwjgl/`) is flagged too: Stein GFX
//!   does not draw with the game's OpenGL calls.
//! - **Stein's own classes** (`dev/xavier/stein/`): the Loader refuses mixins into them.
//! - **Conflicts between mods**: two mods overwriting the same method, redirecting the same call in the same method,
//!   or one overwriting a method another injects into.
//!
//! A mod lists its mixin configurations in `steinmod.json` (`"mixins"`); each configuration names its package, its
//! mixin classes and its refmap (MCP names in the mod's source mapped to the game's obfuscated names). Which methods
//! and injection points a mixin aims at is read from the annotations in its class file.

use std::collections::{BTreeSet, HashMap};
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::classfile::{self, Annotated, Annotation, Value};

/// Where the table is inside the Bridge jar.
pub const TABLE_ENTRY: &str = "steinbridge/rewritten-targets.json";

/// Cap on what is read from one entry of a jar.
const ENTRY_LIMIT: u64 = 16 * 1024 * 1024;

const MIXIN: &str = "Lorg/spongepowered/asm/mixin/Mixin;";
const OVERWRITE: &str = "Lorg/spongepowered/asm/mixin/Overwrite;";
const AT: &str = "Lorg/spongepowered/asm/mixin/injection/At;";

/// The injector annotations of Mixin (in `org/spongepowered/asm/mixin/injection/`).
const MIXIN_INJECTORS: &[&str] = &["Inject", "Redirect", "ModifyArg", "ModifyArgs", "ModifyVariable", "ModifyConstant"];

/// Injection points that sit on a call (or an object creation) inside the target method.
const CALL_POINTS: &[&str] = &["INVOKE", "INVOKE_ASSIGN", "INVOKE_STRING", "NEW"];

/// What a mixin does that may not work, or that clashes with another mod. Shown to the player, never blocking.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixinIssue {
    /// What was found:
    /// - `gfx`: aims at something Stein GFX draws;
    /// - `body`: injects into a method whose body the Bridge replaced;
    /// - `redirect`: injects into a method every call of which goes through the Bridge;
    /// - `redirectCall`: aims at a call the Bridge redirected;
    /// - `lwjgl`: aims at LWJGL (the game's OpenGL);
    /// - `steinClass`: a mixin into Stein's own classes (refused by the Loader);
    /// - `bothOverwrite`, `bothRedirect`: this mod and `other` overwrite the same method / redirect the same call in
    ///   the same method;
    /// - `overwriteInjected`: this mod overwrites a method `other` injects into;
    /// - `injectOverwritten`: this mod injects into a method `other` overwrites.
    pub code: String,
    /// It most likely does not work (otherwise it may only behave differently).
    pub error: bool,
    /// The mixin class, short ("FovMixin").
    pub mixin: String,
    /// What it aims at, readable ("EntityRenderer.getFOVModifier").
    pub target: String,
    /// The other mod, in a conflict (its name).
    pub other: Option<String>,
    /// What to use instead, from the Bridge's table (English); empty when there is none.
    pub hint: String,
}

impl MixinIssue {
    /// What identifies it in the signature of accepted warnings.
    pub fn key(&self) -> String {
        format!("{}:{}:{}:{}", self.code, self.mixin, self.target, self.other.as_deref().unwrap_or(""))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The Bridge's table

/// One rewritten game method.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Target {
    owner: String,
    name: String,
    desc: String,
    mcp: String,
    kind: String,
    severity: String,
    #[serde(rename = "use")]
    use_: String,
    /// For a redirect that applies only inside some methods: "owner.name(desc)" or "owner.name" (every overload).
    #[serde(rename = "in")]
    in_: Vec<String>,
    /// The same methods, readable.
    in_mcp: Vec<String>,
}

impl Target {
    fn readable(&self) -> String {
        if self.mcp.is_empty() {
            format!("{}.{}{}", self.owner, self.name, self.desc)
        } else {
            self.mcp.clone()
        }
    }

    fn error(&self) -> bool {
        self.severity != "warn"
    }

    /// Does this redirect apply inside `host`? The readable name of the matching entry, if so.
    fn applies_in(&self, host: &MethodRef) -> Option<String> {
        self.in_.iter().enumerate().find_map(|(i, m)| {
            let (owner, rest) = m.split_once('.')?;
            let (name, desc) = match rest.find('(') {
                Some(p) => (&rest[..p], Some(&rest[p..])),
                None => (rest, None),
            };
            let hit = owner == host.owner && name == host.name && desc_matches(desc, host.desc.as_deref());
            hit.then(|| self.in_mcp.get(i).cloned().unwrap_or_else(|| m.clone()))
        })
    }
}

/// The table of the installed Bridge, by method name (a selector always has the name).
#[derive(Debug, Default)]
pub struct Table {
    by_name: HashMap<String, Vec<Target>>,
    /// Obfuscated class to readable class, learnt from the table's own entries (for readable conflicts).
    classes: HashMap<String, String>,
    /// "owner.name(desc)" (obfuscated) to readable, from the entries and their `in`/`inMcp` lists.
    methods: HashMap<String, String>,
}

impl Table {
    /// Reads the table from the Bridge jar; an empty table when the jar or the entry is missing (an older Bridge).
    pub fn read(bridge_jar: &Path) -> Table {
        let read = || -> Option<Vec<u8>> {
            let mut zip = zip::ZipArchive::new(std::fs::File::open(bridge_jar).ok()?).ok()?;
            let mut e = zip.by_name(TABLE_ENTRY).ok()?;
            read_entry(&mut e)
        };
        read().map(|b| Table::parse(&b)).unwrap_or_default()
    }

    /// The table from its JSON: a list of entries (or `{"targets": [...]}`). Entries without owner or name are skipped.
    pub fn parse(bytes: &[u8]) -> Table {
        let Ok(raw) = serde_json::from_slice::<serde_json::Value>(bytes) else { return Table::default() };
        let list = match &raw {
            serde_json::Value::Array(l) => l.clone(),
            other => other["targets"].as_array().cloned().unwrap_or_default(),
        };
        let mut t = Table::default();
        for e in list {
            let Ok(target) = serde_json::from_value::<Target>(e) else { continue };
            if target.owner.is_empty() || target.name.is_empty() {
                continue;
            }
            if let Some((class, _)) = target.mcp.split_once('.') {
                t.classes.entry(target.owner.clone()).or_insert_with(|| class.to_string());
            }
            if !target.mcp.is_empty() {
                t.methods.insert(format!("{}.{}{}", target.owner, target.name, target.desc), target.mcp.clone());
            }
            for (m, readable) in target.in_.iter().zip(&target.in_mcp) {
                if m.contains('(') {
                    t.methods.entry(m.clone()).or_insert_with(|| readable.clone());
                }
            }
            t.by_name.entry(target.name.clone()).or_default().push(target);
        }
        t
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    fn find<'a>(&'a self, m: &'a MethodRef) -> impl Iterator<Item = &'a Target> + 'a {
        self.by_name
            .get(&m.name)
            .into_iter()
            .flatten()
            .filter(move |t| t.owner == m.owner && desc_matches(Some(&t.desc), m.desc.as_deref()))
    }

    /// "bfk" as "EntityRenderer" when the table knows it.
    fn class(&self, obf: &str) -> String {
        self.classes.get(obf).cloned().unwrap_or_else(|| obf.replace('/', "."))
    }
}

/// Descriptors match when both are known and equal (a selector may leave out the return type), or one is unknown.
fn desc_matches(a: Option<&str>, b: Option<&str>) -> bool {
    match (a.filter(|d| !d.is_empty()), b.filter(|d| !d.is_empty())) {
        (Some(a), Some(b)) => a == b || (!a.contains(')') || !b.contains(')')) && params(a) == params(b),
        _ => true,
    }
}

fn params(d: &str) -> &str {
    d.split(')').next().unwrap_or(d)
}

// ---------------------------------------------------------------------------------------------------------------
// A mod's mixins

/// A method a selector points to: owner (internal name), name and, when given, descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct MethodRef {
    owner: String,
    name: String,
    desc: Option<String>,
}

impl MethodRef {
    fn same(&self, o: &MethodRef) -> bool {
        self.owner == o.owner && self.name == o.name && desc_matches(self.desc.as_deref(), o.desc.as_deref())
    }
}

/// A target selector as Mixin writes it: `Lowner;name(desc)`, `owner.name(desc)`, `name(desc)`, `name`, or a field
/// (`name:type`). Patterns (`/regex/`, `*`) are not followed.
#[derive(Debug, Clone, PartialEq)]
struct Selector {
    owner: Option<String>,
    name: String,
    desc: Option<String>,
}

impl Selector {
    fn parse(s: &str) -> Option<Selector> {
        let s = s.trim();
        if s.is_empty() || s.starts_with('/') || s.contains('*') {
            return None;
        }
        let mut rest = s;
        let mut owner = None;
        let paren = rest.find('(');
        let semi = rest.find(';');
        if rest.starts_with('L') && semi.is_some_and(|i| paren.is_none_or(|p| i < p)) {
            let i = semi.unwrap_or(0);
            owner = Some(rest[1..i].to_string());
            rest = &rest[i + 1..];
        } else if let Some(dot) = rest[..paren.unwrap_or(rest.len())].rfind('.') {
            owner = Some(rest[..dot].replace('.', "/"));
            rest = &rest[dot + 1..];
        }
        // A field ("name:Ltype;") keeps only its name; a constructor target of NEW may be just a class.
        let rest = rest.split(':').next().unwrap_or(rest);
        let (name, desc) = match rest.find('(') {
            Some(p) => (&rest[..p], Some(rest[p..].to_string())),
            None => (rest, None),
        };
        if name.is_empty() {
            // "Lowner;" alone: the class itself (NEW).
            return owner.map(|o| Selector { owner: Some(o), name: "<init>".into(), desc: None });
        }
        Some(Selector { owner, name: name.to_string(), desc })
    }
}

/// One injection point.
#[derive(Debug, Clone, PartialEq)]
struct At {
    value: String,
    /// The `target`, through the refmap, and as the mod's source wrote it.
    target: Option<(Selector, String)>,
}

/// One injector or `@Overwrite` method of a mixin.
#[derive(Debug, Clone, PartialEq)]
struct Injector {
    /// The annotation's simple name ("Inject", "WrapOperation", "Overwrite").
    kind: String,
    /// The methods it goes into, through the refmap, and as the source wrote them.
    methods: Vec<(Selector, String)>,
    ats: Vec<At>,
}

/// A mixin class: its short name, its target classes and its injectors.
#[derive(Debug, Clone, PartialEq)]
struct Mixin {
    class: String,
    targets: Vec<String>,
    injectors: Vec<Injector>,
}

/// The mixins of one mod.
#[derive(Debug, Default)]
pub struct ModMixins {
    mixins: Vec<Mixin>,
}

impl ModMixins {
    pub fn is_empty(&self) -> bool {
        self.mixins.is_empty()
    }
}

/// Reads the mixins of a `.steinmod`: the configurations in `steinmod.json` (`"mixins"`), their refmaps and the
/// annotations of each mixin class. What cannot be read is left out (the Loader reports a broken configuration).
pub fn read_mixins<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, manifest: &serde_json::Value) -> ModMixins {
    let mut out = ModMixins::default();
    let configs = manifest["mixins"].as_array().cloned().unwrap_or_default();
    for file in configs.iter().filter_map(|c| c.as_str()) {
        let Some(config) = json_entry(zip, file) else { continue };
        let pkg = config["package"].as_str().unwrap_or("").replace('.', "/");
        let refmap = config["refmap"].as_str().and_then(|f| json_entry(zip, f)).unwrap_or_default();
        let names = ["mixins", "client"]
            .iter()
            .flat_map(|k| config[*k].as_array().cloned().unwrap_or_default())
            .filter_map(|v| v.as_str().map(|s| s.replace('.', "/")))
            .collect::<Vec<_>>();
        for name in names {
            let internal = if pkg.is_empty() { name } else { format!("{pkg}/{name}") };
            let Some(bytes) = zip.by_name(&format!("{internal}.class")).ok().and_then(|mut e| read_entry(&mut e))
            else {
                continue;
            };
            let Some(class) = classfile::annotations(&bytes) else { continue };
            let map = refmap["mappings"][&class.name].as_object().cloned().unwrap_or_default();
            let mapped = |s: &str| map.get(s).and_then(|v| v.as_str()).unwrap_or(s).to_string();
            if let Some(m) = mixin(&class, &mapped) {
                out.mixins.push(m);
            }
        }
    }
    out
}

fn json_entry<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<serde_json::Value> {
    let mut e = zip.by_name(name).ok()?;
    serde_json::from_slice(&read_entry(&mut e)?).ok()
}

fn read_entry(e: &mut impl Read) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    e.take(ENTRY_LIMIT).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// A mixin from its class file; `None` for a class without `@Mixin`.
fn mixin(class: &Annotated, mapped: &dyn Fn(&str) -> String) -> Option<Mixin> {
    let m = class.annotations.iter().find(|a| a.desc == MIXIN)?;
    let mut targets = Vec::new();
    for v in m.get("value").map(Value::items).unwrap_or_default() {
        if let Value::Class(d) = v {
            targets.push(d.trim_start_matches('L').trim_end_matches(';').to_string());
        }
    }
    for v in m.get("targets").map(Value::items).unwrap_or_default() {
        if let Value::Str(s) = v {
            targets.push(mapped(s).replace('.', "/"));
        }
    }
    let mut injectors = Vec::new();
    for method in &class.methods {
        for a in &method.annotations {
            if a.desc == OVERWRITE {
                let sel = Selector { owner: None, name: method.name.clone(), desc: Some(method.desc.clone()) };
                injectors.push(Injector {
                    kind: "Overwrite".into(),
                    methods: vec![(sel, method.name.clone())],
                    ats: vec![],
                });
            } else if let Some(kind) = injector_kind(&a.desc) {
                injectors.push(injector(kind, a, mapped));
            }
        }
    }
    let short = class.name.rsplit('/').next().unwrap_or(&class.name).replace('$', ".");
    Some(Mixin { class: short, targets, injectors })
}

/// The simple name of an injector annotation, or `None` for any other annotation.
fn injector_kind(desc: &str) -> Option<String> {
    let simple = desc.trim_end_matches(';').rsplit('/').next()?;
    let mixin = desc.starts_with("Lorg/spongepowered/asm/mixin/injection/") && MIXIN_INJECTORS.contains(&simple);
    let extras = desc.starts_with("Lcom/llamalad7/mixinextras/injector/");
    (mixin || extras).then(|| simple.to_string())
}

fn injector(kind: String, a: &Annotation, mapped: &dyn Fn(&str) -> String) -> Injector {
    let methods = a
        .get("method")
        .map(Value::items)
        .unwrap_or_default()
        .iter()
        .filter_map(|v| match v {
            Value::Str(s) => Selector::parse(&mapped(s)).map(|sel| (sel, s.clone())),
            _ => None,
        })
        .collect();
    let mut ats = Vec::new();
    for v in a.get("at").map(Value::items).unwrap_or_default() {
        let Value::Ann(at) = v else { continue };
        if at.desc != AT {
            continue;
        }
        let value = match at.get("value") {
            Some(Value::Str(s)) => s.clone(),
            _ => String::new(),
        };
        let target = match at.get("target") {
            Some(Value::Str(s)) => Selector::parse(&mapped(s)).map(|sel| (sel, s.clone())),
            _ => None,
        };
        ats.push(At { value, target });
    }
    Injector { kind, methods, ats }
}

// ---------------------------------------------------------------------------------------------------------------
// The checks

/// The issues of one mod against the table, and what it changes (for the conflicts).
fn table_issues(m: &ModMixins, table: &Table) -> BTreeSet<MixinIssue> {
    let mut out = BTreeSet::new();
    for mx in &m.mixins {
        let issue = |code: &str, error: bool, target: String, hint: &str| MixinIssue {
            code: code.into(),
            error,
            mixin: mx.class.clone(),
            target,
            other: None,
            hint: hint.into(),
        };
        for t in &mx.targets {
            if t.starts_with("dev/xavier/stein/") {
                out.insert(issue("steinClass", true, t.replace('/', "."), ""));
            } else if t.starts_with("org/lwjgl/") {
                out.insert(issue("lwjgl", true, t.replace('/', "."), ""));
            }
        }
        for inj in &mx.injectors {
            for (host, _) in hosts(mx, inj) {
                for t in table.find(&host) {
                    match t.kind.as_str() {
                        "gfx" => out.insert(issue("gfx", true, t.readable(), &t.use_)),
                        "body" if !at_boundary(inj) => out.insert(issue("body", t.error(), t.readable(), &t.use_)),
                        "redirect" if t.in_.is_empty() => {
                            out.insert(issue("redirect", t.error(), t.readable(), &t.use_))
                        }
                        _ => false,
                    };
                }
                for at in &inj.ats {
                    let Some((sel, raw)) = &at.target else { continue };
                    let Some(owner) = &sel.owner else { continue };
                    if owner.starts_with("org/lwjgl/") {
                        out.insert(issue("lwjgl", true, readable_raw(raw, owner, &sel.name), ""));
                        continue;
                    }
                    if !CALL_POINTS.contains(&at.value.as_str()) {
                        continue;
                    }
                    let call = MethodRef { owner: owner.clone(), name: sel.name.clone(), desc: sel.desc.clone() };
                    for t in table.find(&call) {
                        match t.kind.as_str() {
                            "gfx" => {
                                out.insert(issue("gfx", true, t.readable(), &t.use_));
                            }
                            "redirect" if t.in_.is_empty() => {
                                out.insert(issue("redirectCall", true, t.readable(), &t.use_));
                            }
                            "redirect" => {
                                if let Some(inside) = t.applies_in(&host) {
                                    let target = format!("{} ({inside})", t.readable());
                                    out.insert(issue("redirectCall", true, target, &t.use_));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    out
}

/// An injector that acts only at the start or the end of its method, which still run when the Bridge replaced the body:
/// `@Inject` with every point at HEAD, RETURN or TAIL, `@ModifyReturnValue` and `@WrapMethod`. Everything else
/// (points inside the body, `@Overwrite`) depends on the body.
fn at_boundary(inj: &Injector) -> bool {
    match inj.kind.as_str() {
        "ModifyReturnValue" | "WrapMethod" => true,
        "Inject" => {
            !inj.ats.is_empty() && inj.ats.iter().all(|a| matches!(a.value.as_str(), "HEAD" | "RETURN" | "TAIL"))
        }
        _ => false,
    }
}

/// The methods an injector goes into, with the selector as the source wrote it: each selector, in its own class or in
/// each target class of the mixin.
fn hosts<'a>(mx: &Mixin, inj: &'a Injector) -> Vec<(MethodRef, &'a str)> {
    let mut out = Vec::new();
    for (sel, raw) in &inj.methods {
        let owners = match &sel.owner {
            Some(o) => vec![o.clone()],
            None => mx.targets.clone(),
        };
        for owner in owners {
            out.push((MethodRef { owner, name: sel.name.clone(), desc: sel.desc.clone() }, raw.as_str()));
        }
    }
    out
}

/// A selector as the mod's source wrote it, readable: "Lnet/minecraft/x/EntityRenderer;foo(F)V" as
/// "EntityRenderer.foo"; without a class in it, the obfuscated one.
fn readable_raw(raw: &str, owner: &str, name: &str) -> String {
    match Selector::parse(raw) {
        Some(Selector { owner: Some(o), name: n, .. }) => format!("{}.{n}", short(&o)),
        Some(Selector { name: n, .. }) => format!("{}.{n}", short(owner)),
        None => format!("{}.{name}", short(owner)),
    }
}

fn short(internal: &str) -> String {
    internal.rsplit('/').next().unwrap_or(internal).replace('$', ".")
}

/// What a mod changes, for the conflicts: (method, readable, mixin) and, for redirects, the call too.
#[derive(Default)]
struct Footprint {
    overwrites: Vec<(MethodRef, String, String)>,
    injects: Vec<(MethodRef, String, String)>,
    /// (method, call, "method → call" readable, mixin).
    redirects: Vec<(MethodRef, MethodRef, String, String)>,
}

fn footprint(m: &ModMixins, table: &Table) -> Footprint {
    let mut f = Footprint::default();
    for mx in &m.mixins {
        for inj in &mx.injectors {
            for (host, raw) in hosts(mx, inj) {
                let readable = readable_method(raw, &host, table);
                match inj.kind.as_str() {
                    "Overwrite" => f.overwrites.push((host, readable, mx.class.clone())),
                    kind => {
                        if kind == "Redirect" {
                            for at in &inj.ats {
                                let Some((Selector { owner: Some(o), name, desc }, raw_call)) = &at.target else {
                                    continue;
                                };
                                let call = MethodRef { owner: o.clone(), name: name.clone(), desc: desc.clone() };
                                let both = format!("{readable} → {}", readable_method(raw_call, &call, table));
                                f.redirects.push((host.clone(), call, both, mx.class.clone()));
                            }
                        }
                        f.injects.push((host, readable, mx.class.clone()));
                    }
                }
            }
        }
    }
    f
}

/// A method for the player: as the mod's source named it when that names the class; else as the table knows it
/// ("EntityRenderer.updateCameraAndRender"); else the class as the table knows it and the source's name.
fn readable_method(raw: &str, host: &MethodRef, table: &Table) -> String {
    let known = || table.methods.get(&format!("{}.{}{}", host.owner, host.name, host.desc.as_deref()?)).cloned();
    match Selector::parse(raw) {
        Some(Selector { owner: Some(o), name, .. }) => format!("{}.{name}", short(&o)),
        _ if known().is_some() => known().unwrap_or_default(),
        Some(Selector { name, .. }) => format!("{}.{name}", table.class(&host.owner)),
        None => format!("{}.{}", table.class(&host.owner), host.name),
    }
}

/// A mod's id, its name (for the other side of a conflict) and its mixins.
pub struct ModEntry<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub mixins: &'a ModMixins,
}

/// The mixin issues of each mod (by id), against the table and against each other. Mods without issues are absent.
pub fn check(mods: &[ModEntry], table: &Table) -> HashMap<String, Vec<MixinIssue>> {
    let mut found: HashMap<String, BTreeSet<MixinIssue>> = HashMap::new();
    for m in mods {
        let issues = table_issues(m.mixins, table);
        if !issues.is_empty() {
            found.entry(m.id.to_string()).or_default().extend(issues);
        }
    }
    let prints: Vec<Footprint> = mods.iter().map(|m| footprint(m.mixins, table)).collect();
    for i in 0..mods.len() {
        for j in 0..mods.len() {
            if i == j || mods[i].id == mods[j].id {
                continue;
            }
            let (a, b) = (&prints[i], &prints[j]);
            let mut add = |code: &str, error: bool, mixin: &str, target: &str| {
                found.entry(mods[i].id.to_string()).or_default().insert(MixinIssue {
                    code: code.into(),
                    error,
                    mixin: mixin.into(),
                    target: target.into(),
                    other: Some(mods[j].name.to_string()),
                    hint: String::new(),
                });
            };
            for (m, readable, mixin) in &a.overwrites {
                if b.overwrites.iter().any(|(o, ..)| o.same(m)) {
                    add("bothOverwrite", true, mixin, readable);
                }
                if b.injects.iter().any(|(o, ..)| o.same(m)) {
                    add("overwriteInjected", false, mixin, readable);
                }
            }
            for (m, readable, mixin) in &a.injects {
                if b.overwrites.iter().any(|(o, ..)| o.same(m)) {
                    add("injectOverwritten", false, mixin, readable);
                }
            }
            for (m, call, readable, mixin) in &a.redirects {
                if b.redirects.iter().any(|(o, c, ..)| o.same(m) && c.same(call)) {
                    add("bothRedirect", true, mixin, readable);
                }
            }
        }
    }
    found.into_iter().map(|(k, v)| (k, v.into_iter().collect())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classfile::build::{class, A, V};
    use std::io::Write;

    const INJECT: &str = "Lorg/spongepowered/asm/mixin/injection/Inject;";
    const REDIRECT: &str = "Lorg/spongepowered/asm/mixin/injection/Redirect;";
    const WRAP_OP: &str = "Lcom/llamalad7/mixinextras/injector/wrapoperation/WrapOperation;";
    const MODIFY_RV: &str = "Lcom/llamalad7/mixinextras/injector/ModifyReturnValue;";

    fn table() -> Table {
        Table::parse(
            br#"[
          {"owner": "bct", "name": "a", "desc": "(F)V", "mcp": "ModelRenderer.render", "kind": "gfx",
           "severity": "error", "use": "Use EntityAppearance."},
          {"owner": "aea", "name": "b", "desc": "(Ladq;Lcj;)I", "mcp": "BiomeColorHelper.getFoliageColorAtPos",
           "kind": "body", "severity": "warn", "use": "Inject at HEAD or RETURN only."},
          {"owner": "bfk", "name": "a", "desc": "(FZ)F", "mcp": "EntityRenderer.getFOVModifier", "kind": "redirect",
           "severity": "warn", "use": "Use the FovCompute event."},
          {"owner": "bet", "name": "o", "desc": "()F", "mcp": "AbstractClientPlayer.getFovModifier",
           "kind": "redirect", "severity": "error", "use": "Use the FovCompute event.",
           "in": ["bfk.l()V"], "inMcp": ["EntityRenderer.updateFovModifierHand"]},
          {"owner": "", "name": "x", "kind": "gfx"}
        ]"#,
        )
    }

    fn at(value: &'static str, target: Option<&'static str>) -> V {
        let mut v = vec![("value", V::S(value))];
        if let Some(t) = target {
            v.push(("target", V::S(t)));
        }
        V::A(A(AT, v))
    }

    /// A mod jar in memory: steinmod.json, a mixin config, a refmap and the given mixin classes (package `my/mod/mixin`).
    fn jar(
        id: &str,
        classes: Vec<(&str, Vec<u8>)>,
        refmap: serde_json::Value,
    ) -> zip::ZipArchive<std::io::Cursor<Vec<u8>>> {
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        let names: Vec<&str> = classes.iter().map(|(n, _)| *n).collect();
        let files = [
            ("steinmod.json", serde_json::json!({"id": id, "version": "1.0", "mixins": [format!("{id}.mixins.json")]})),
            (
                &*format!("{id}.mixins.json"),
                serde_json::json!({"package": "my.mod.mixin", "mixins": names, "refmap": format!("{id}.refmap.json")}),
            ),
            (&*format!("{id}.refmap.json"), refmap),
        ];
        for (n, v) in files {
            w.start_file(n, opts).unwrap();
            w.write_all(v.to_string().as_bytes()).unwrap();
        }
        for (n, b) in classes {
            w.start_file(format!("my/mod/mixin/{n}.class"), opts).unwrap();
            w.write_all(&b).unwrap();
        }
        zip::ZipArchive::new(w.finish().unwrap()).unwrap()
    }

    fn read(mut z: zip::ZipArchive<std::io::Cursor<Vec<u8>>>) -> ModMixins {
        let manifest: serde_json::Value = {
            let mut s = String::new();
            z.by_name("steinmod.json").unwrap().read_to_string(&mut s).unwrap();
            serde_json::from_str(&s).unwrap()
        };
        read_mixins(&mut z, &manifest)
    }

    fn mixin_ann(target: &'static str) -> A {
        A(MIXIN, vec![("value", V::Arr(vec![V::C(target)]))])
    }

    fn inj(desc: &'static str, method: &'static str, ats: Vec<V>) -> A {
        A(desc, vec![("method", V::Arr(vec![V::S(method)])), ("at", V::Arr(ats))])
    }

    fn codes(issues: &[MixinIssue]) -> Vec<(String, bool, String)> {
        issues.iter().map(|i| (i.code.clone(), i.error, i.target.clone())).collect()
    }

    #[test]
    fn selectors() {
        let p = |s| Selector::parse(s);
        assert_eq!(
            p("Lbfk;a(FZ)F"),
            Some(Selector { owner: Some("bfk".into()), name: "a".into(), desc: Some("(FZ)F".into()) })
        );
        assert_eq!(p("render(F)V"), Some(Selector { owner: None, name: "render".into(), desc: Some("(F)V".into()) }));
        assert_eq!(
            p("net.minecraft.A.b"),
            Some(Selector { owner: Some("net/minecraft/A".into()), name: "b".into(), desc: None })
        );
        assert_eq!(p("Lave;h:I"), Some(Selector { owner: Some("ave".into()), name: "h".into(), desc: None }));
        assert_eq!(p("Lbct;"), Some(Selector { owner: Some("bct".into()), name: "<init>".into(), desc: None }));
        assert_eq!(p("/re.*/"), None);
        assert_eq!(p("render*"), None);
        assert_eq!(p(""), None);
    }

    #[test]
    fn table_reads_both_shapes_and_skips_bad_entries() {
        let t = table();
        assert_eq!(t.by_name.values().map(Vec::len).sum::<usize>(), 4);
        assert_eq!(t.class("bfk"), "EntityRenderer");
        let wrapped = Table::parse(br#"{"targets": [{"owner": "a", "name": "b", "kind": "gfx"}]}"#);
        assert!(!wrapped.is_empty());
        assert!(Table::parse(b"not json").is_empty());
    }

    #[test]
    fn mixins_against_the_table() {
        // Into a gfx method (through the refmap), into a body at HEAD, @WrapOperation on a call the Bridge redirects
        // everywhere, a call redirected only inside the method it injects into, and a GL call.
        let fov = class(
            "my/mod/mixin/FovMixin",
            vec![mixin_ann("Lbfk;")],
            vec![
                ("onFov", "()V", vec![inj(WRAP_OP, "updateFovModifierHand", vec![at("INVOKE", Some("Lbet;o()F"))])]),
                ("onCall", "()V", vec![inj(WRAP_OP, "Lbfk;x()V", vec![at("INVOKE", Some("Lbfk;a(FZ)F"))])]),
                (
                    "onGl",
                    "()V",
                    vec![inj(INJECT, "Lbfk;x()V", vec![at("INVOKE", Some("Lorg/lwjgl/opengl/GL11;glColor4f(FFFF)V"))])],
                ),
                // Same call, but not inside the listed method: fine.
                ("onOther", "()V", vec![inj(WRAP_OP, "Lbfk;y()V", vec![at("INVOKE", Some("Lbet;o()F"))])]),
            ],
        );
        let model = class(
            "my/mod/mixin/ModelMixin",
            vec![A(MIXIN, vec![("targets", V::Arr(vec![V::S("net.minecraft.client.model.ModelRenderer")]))])],
            vec![("onRender", "(F)V", vec![inj(INJECT, "render", vec![at("HEAD", None)])])],
        );
        let biome = class(
            "my/mod/mixin/BiomeMixin",
            vec![mixin_ann("Laea;")],
            vec![
                ("ret", "(I)I", vec![A(MODIFY_RV, vec![("method", V::Arr(vec![V::S("Laea;b(Ladq;Lcj;)I")]))])]),
                (
                    "var",
                    "(I)I",
                    vec![inj(
                        "Lorg/spongepowered/asm/mixin/injection/ModifyVariable;",
                        "Laea;b(Ladq;Lcj;)I",
                        vec![at("STORE", None)],
                    )],
                ),
            ],
        );
        let stein = class(
            "my/mod/mixin/SteinMixin",
            vec![A(MIXIN, vec![("targets", V::Arr(vec![V::S("dev.xavier.stein.loader.Loader")]))])],
            vec![],
        );
        let refmap = serde_json::json!({"mappings": {
            "my/mod/mixin/FovMixin": {"updateFovModifierHand": "Lbfk;l()V"},
            "my/mod/mixin/ModelMixin": {"net.minecraft.client.model.ModelRenderer": "bct", "render": "Lbct;a(F)V"}
        }});
        let m = read(jar(
            "fovmod",
            vec![("FovMixin", fov), ("ModelMixin", model), ("BiomeMixin", biome), ("SteinMixin", stein)],
            refmap,
        ));
        assert_eq!(m.mixins.len(), 4);
        let found = check(&[ModEntry { id: "fovmod", name: "Fov Mod", mixins: &m }], &table());
        let issues = &found["fovmod"];
        let c = codes(issues);
        let e = |code: &str, error, target: &str| (code.to_string(), error, target.to_string());
        assert!(c.contains(&e(
            "redirectCall",
            true,
            "AbstractClientPlayer.getFovModifier (EntityRenderer.updateFovModifierHand)"
        )));
        assert!(c.contains(&e("redirectCall", true, "EntityRenderer.getFOVModifier")));
        assert!(c.contains(&e("lwjgl", true, "GL11.glColor4f")));
        assert!(c.contains(&e("gfx", true, "ModelRenderer.render")));
        assert!(c.contains(&e("body", false, "BiomeColorHelper.getFoliageColorAtPos")));
        assert!(c.contains(&e("steinClass", true, "dev.xavier.stein.loader.Loader")));
        assert_eq!(c.len(), 6, "{c:?}");
        let gfx = issues.iter().find(|i| i.code == "gfx").unwrap();
        assert_eq!((gfx.mixin.as_str(), gfx.hint.as_str()), ("ModelMixin", "Use EntityAppearance."));
    }

    #[test]
    fn a_replaced_body_flags_only_what_depends_on_it() {
        const WRAP_METHOD: &str = "Lcom/llamalad7/mixinextras/injector/wrapmethod/WrapMethod;";
        const MODIFY_CONSTANT: &str = "Lorg/spongepowered/asm/mixin/injection/ModifyConstant;";
        let target = "Laea;b(Ladq;Lcj;)I";
        let only = |method: (&'static str, &'static str, Vec<A>)| {
            let b = class("my/mod/mixin/BiomeMixin", vec![mixin_ann("Laea;")], vec![method]);
            let m = read(jar("a", vec![("BiomeMixin", b)], serde_json::json!({})));
            codes(check(&[ModEntry { id: "a", name: "A", mixins: &m }], &table()).get("a").map_or(&[][..], |v| v))
        };
        let body = vec![("body".to_string(), false, "BiomeColorHelper.getFoliageColorAtPos".to_string())];
        let method = |d| A(d, vec![("method", V::Arr(vec![V::S(target)]))]);
        // At the boundary: still runs.
        assert!(only(("h", "()V", vec![inj(INJECT, target, vec![at("HEAD", None)])])).is_empty());
        assert!(only(("r", "()V", vec![inj(INJECT, target, vec![at("RETURN", None), at("TAIL", None)])])).is_empty());
        assert!(only(("v", "(I)I", vec![method(MODIFY_RV)])).is_empty());
        assert!(only(("w", "()I", vec![method(WRAP_METHOD)])).is_empty());
        // Inside the body, or replacing it: warned.
        assert_eq!(only(("i", "()V", vec![inj(INJECT, target, vec![at("INVOKE", Some("Lx;y()V"))])])), body);
        assert_eq!(
            only(("j", "()V", vec![inj(INJECT, target, vec![at("HEAD", None), at("FIELD", Some("Lx;f:I"))])])),
            body
        );
        assert_eq!(only(("c", "(I)I", vec![method(MODIFY_CONSTANT)])), body);
        assert_eq!(only(("o", "()V", vec![inj(WRAP_OP, target, vec![at("INVOKE", Some("Lx;y()V"))])])), body);
        assert_eq!(only(("b", "(Ladq;Lcj;)I", vec![A(OVERWRITE, vec![])])), body);
    }

    #[test]
    fn injecting_into_a_redirected_method_follows_its_severity() {
        let fov = class(
            "my/mod/mixin/FovMixin",
            vec![mixin_ann("Lbfk;")],
            vec![("onFov", "()V", vec![inj(INJECT, "a(FZ)F", vec![at("RETURN", None)])])],
        );
        // A redirect with "in" does not flag injecting into the method itself.
        let player = class(
            "my/mod/mixin/PlayerMixin",
            vec![mixin_ann("Lbet;")],
            vec![("onFov", "()V", vec![inj(INJECT, "o()F", vec![at("HEAD", None)])])],
        );
        let m = read(jar("a", vec![("FovMixin", fov), ("PlayerMixin", player)], serde_json::json!({})));
        let found = check(&[ModEntry { id: "a", name: "A", mixins: &m }], &table());
        assert_eq!(codes(&found["a"]), [("redirect".to_string(), false, "EntityRenderer.getFOVModifier".to_string())]);
    }

    #[test]
    fn conflicts_between_mods() {
        let over =
            |cls: &'static str| class(cls, vec![mixin_ann("Lave;")], vec![("a", "(I)V", vec![A(OVERWRITE, vec![])])]);
        let redirect = |cls: &'static str| {
            class(
                cls,
                vec![mixin_ann("Lave;")],
                vec![(
                    "r",
                    "()V",
                    vec![A(
                        REDIRECT,
                        vec![("method", V::Arr(vec![V::S("b()V")])), ("at", at("INVOKE", Some("Lavn;c()I")))],
                    )],
                )],
            )
        };
        let inject = |cls: &'static str| {
            class(cls, vec![mixin_ann("Lave;")], vec![("i", "()V", vec![inj(INJECT, "a(I)V", vec![at("HEAD", None)])])])
        };
        let a = read(jar(
            "a",
            vec![("A1", over("my/mod/mixin/A1")), ("A2", redirect("my/mod/mixin/A2"))],
            serde_json::json!({}),
        ));
        let b = read(jar(
            "b",
            vec![("B1", over("my/mod/mixin/B1")), ("B2", redirect("my/mod/mixin/B2"))],
            serde_json::json!({}),
        ));
        let c = read(jar("c", vec![("C1", inject("my/mod/mixin/C1"))], serde_json::json!({})));
        let mods = [
            ModEntry { id: "a", name: "Mod A", mixins: &a },
            ModEntry { id: "b", name: "Mod B", mixins: &b },
            ModEntry { id: "c", name: "Mod C", mixins: &c },
        ];
        let found = check(&mods, &Table::default());
        let summary = |id: &str| {
            let mut v: Vec<(String, String)> =
                found[id].iter().map(|i| (i.code.clone(), i.other.clone().unwrap_or_default())).collect();
            v.sort();
            v
        };
        let s = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            summary("a"),
            [s("bothOverwrite", "Mod B"), s("bothRedirect", "Mod B"), s("overwriteInjected", "Mod C")]
        );
        assert_eq!(summary("c"), [s("injectOverwritten", "Mod A"), s("injectOverwritten", "Mod B")]);
        let r = found["a"].iter().find(|i| i.code == "bothRedirect").unwrap();
        assert_eq!(r.target, "ave.b → avn.c");
        // One mod alone conflicts with nothing.
        assert!(check(&mods[..1], &Table::default()).is_empty());
    }

    #[test]
    fn mods_without_mixins_or_with_broken_configs() {
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        w.start_file("steinmod.json", opts).unwrap();
        w.write_all(br#"{"id": "x", "mixins": ["missing.json", "bad.json", 3]}"#).unwrap();
        w.start_file("bad.json", opts).unwrap();
        w.write_all(br#"{"package": "p", "mixins": ["Nope"], "refmap": "nope.json"}"#).unwrap();
        let z = zip::ZipArchive::new(w.finish().unwrap()).unwrap();
        assert!(read(z).is_empty());
    }
}
