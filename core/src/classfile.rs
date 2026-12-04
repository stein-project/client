/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! Just enough of the Java class file format for the checks before the game opens: the constant pool, and the
//! annotations of a class and of its methods (both retentions: Mixin's are kept only in the class file). Every read is
//! bounds-checked; a file that is cut short or malformed reads as `None`, never as a panic.

/// A constant pool entry, as far as the checks need it.
pub(crate) enum Cp {
    Utf8(String),
    Class(u16),
    Ref(u16, u16),
    NameType(u16, u16),
    Other,
}

/// A big-endian cursor over the bytes of a class file.
pub(crate) struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(b: &'a [u8]) -> Self {
        Reader { b, at: 0 }
    }
    pub(crate) fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }
    pub(crate) fn u1(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }
    pub(crate) fn u2(&mut self) -> Option<u16> {
        let s = self.bytes(2)?;
        Some(u16::from_be_bytes([s[0], s[1]]))
    }
    pub(crate) fn u4(&mut self) -> Option<u32> {
        let s = self.bytes(4)?;
        Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    }
}

/// Reads the magic number, the versions and the constant pool (index 0 is a placeholder, as in the format).
pub(crate) fn constant_pool(r: &mut Reader) -> Option<Vec<Cp>> {
    if r.u4()? != 0xCAFE_BABE {
        return None;
    }
    r.u2()?;
    r.u2()?;
    let count = r.u2()? as usize;
    let mut cp: Vec<Cp> = Vec::with_capacity(count);
    cp.push(Cp::Other);
    while cp.len() < count {
        let tag = r.u1()?;
        let entry = match tag {
            1 => {
                let n = r.u2()? as usize;
                Cp::Utf8(String::from_utf8_lossy(r.bytes(n)?).into_owned())
            }
            7 => Cp::Class(r.u2()?),
            9..=11 => Cp::Ref(r.u2()?, r.u2()?),
            12 => Cp::NameType(r.u2()?, r.u2()?),
            3 | 4 => {
                r.u4()?;
                Cp::Other
            }
            5 | 6 => {
                r.bytes(8)?;
                // Long and double take two slots.
                cp.push(Cp::Other);
                Cp::Other
            }
            8 | 16 | 19 | 20 => {
                r.u2()?;
                Cp::Other
            }
            15 => {
                r.u1()?;
                r.u2()?;
                Cp::Other
            }
            17 | 18 => {
                r.u4()?;
                Cp::Other
            }
            _ => return None,
        };
        cp.push(entry);
    }
    Some(cp)
}

/// The text of a `Utf8` entry.
pub(crate) fn utf(cp: &[Cp], i: u16) -> Option<&str> {
    match cp.get(i as usize) {
        Some(Cp::Utf8(s)) => Some(s.as_str()),
        _ => None,
    }
}

/// The internal name of a `Class` entry.
pub(crate) fn class_name(cp: &[Cp], i: u16) -> Option<&str> {
    match cp.get(i as usize) {
        Some(Cp::Class(n)) => utf(cp, *n),
        _ => None,
    }
}

/// An annotation: its type descriptor ("Lorg/spongepowered/asm/mixin/Mixin;") and its values in file order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Annotation {
    pub desc: String,
    pub values: Vec<(String, Value)>,
}

impl Annotation {
    /// The value of an element, if present.
    pub(crate) fn get(&self, key: &str) -> Option<&Value> {
        self.values.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

/// An annotation element value. Numbers and booleans are not needed by any check, so they only keep their place.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Str(String),
    /// An enum constant: (type descriptor, constant name).
    Enum(String, String),
    /// A class literal, as a descriptor ("Lbfk;").
    Class(String),
    Ann(Annotation),
    Array(Vec<Value>),
    Other,
}

impl Value {
    /// The value as a list: an array's items, or the value itself (an annotation element of array type may be written
    /// with a single value in source, but the compiler always stores an array; this accepts both).
    pub(crate) fn items(&self) -> &[Value] {
        match self {
            Value::Array(v) => v,
            other => std::slice::from_ref(other),
        }
    }
}

/// A method and its annotations.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Method {
    pub name: String,
    pub desc: String,
    pub annotations: Vec<Annotation>,
}

/// A class's name and the annotations on it and on its methods.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Annotated {
    pub name: String,
    pub annotations: Vec<Annotation>,
    pub methods: Vec<Method>,
}

/// Nesting allowed in annotation values: real ones go two or three deep; this only stops a crafted file.
const MAX_DEPTH: u32 = 16;

/// Reads a class file's name and the annotations (visible and invisible) of the class and of its methods.
pub(crate) fn annotations(b: &[u8]) -> Option<Annotated> {
    let mut r = Reader::new(b);
    let cp = constant_pool(&mut r)?;
    r.u2()?;
    let name = class_name(&cp, r.u2()?)?.to_string();
    r.u2()?;
    for _ in 0..r.u2()? {
        r.u2()?;
    }
    // Fields: skipped with their attributes.
    for _ in 0..r.u2()? {
        r.bytes(6)?;
        skip_attributes(&mut r)?;
    }
    let mut methods = Vec::new();
    for _ in 0..r.u2()? {
        r.u2()?;
        let (n, d) = (r.u2()?, r.u2()?);
        let annotations = attributes(&mut r, &cp)?;
        let (Some(n), Some(d)) = (utf(&cp, n), utf(&cp, d)) else { return None };
        methods.push(Method { name: n.to_string(), desc: d.to_string(), annotations });
    }
    let annotations = attributes(&mut r, &cp)?;
    Some(Annotated { name, annotations, methods })
}

fn skip_attributes(r: &mut Reader) -> Option<()> {
    for _ in 0..r.u2()? {
        r.u2()?;
        let len = r.u4()? as usize;
        r.bytes(len)?;
    }
    Some(())
}

/// Reads a list of attributes, keeping the annotations of both retentions.
fn attributes(r: &mut Reader, cp: &[Cp]) -> Option<Vec<Annotation>> {
    let mut out = Vec::new();
    for _ in 0..r.u2()? {
        let name = utf(cp, r.u2()?);
        let len = r.u4()? as usize;
        let body = r.bytes(len)?;
        if matches!(name, Some("RuntimeVisibleAnnotations" | "RuntimeInvisibleAnnotations")) {
            let mut a = Reader::new(body);
            for _ in 0..a.u2()? {
                out.push(annotation(&mut a, cp, 0)?);
            }
        }
    }
    Some(out)
}

fn annotation(r: &mut Reader, cp: &[Cp], depth: u32) -> Option<Annotation> {
    if depth > MAX_DEPTH {
        return None;
    }
    let desc = utf(cp, r.u2()?)?.to_string();
    let mut values = Vec::new();
    for _ in 0..r.u2()? {
        let key = utf(cp, r.u2()?)?.to_string();
        values.push((key, value(r, cp, depth)?));
    }
    Some(Annotation { desc, values })
}

fn value(r: &mut Reader, cp: &[Cp], depth: u32) -> Option<Value> {
    if depth > MAX_DEPTH {
        return None;
    }
    Some(match r.u1()? {
        b's' => Value::Str(utf(cp, r.u2()?)?.to_string()),
        b'B' | b'C' | b'D' | b'F' | b'I' | b'J' | b'S' | b'Z' => {
            r.u2()?;
            Value::Other
        }
        b'e' => {
            let t = utf(cp, r.u2()?)?.to_string();
            Value::Enum(t, utf(cp, r.u2()?)?.to_string())
        }
        b'c' => Value::Class(utf(cp, r.u2()?)?.to_string()),
        b'@' => Value::Ann(annotation(r, cp, depth + 1)?),
        b'[' => {
            let n = r.u2()?;
            let mut items = Vec::with_capacity(n.min(256) as usize);
            for _ in 0..n {
                items.push(value(r, cp, depth + 1)?);
            }
            Value::Array(items)
        }
        _ => return None,
    })
}

/// Builds tiny class files for tests: only what [`annotations`] and the Loader-reference scan read.
#[cfg(test)]
pub(crate) mod build {
    /// An element value to write.
    pub enum V {
        S(&'static str),
        I(i32),
        E(&'static str, &'static str),
        C(&'static str),
        A(A),
        Arr(Vec<V>),
    }

    /// An annotation to write.
    pub struct A(pub &'static str, pub Vec<(&'static str, V)>);

    /// A class file: its name, class annotations and methods (name, descriptor, annotations). Annotations go into
    /// `RuntimeInvisibleAnnotations`, as Mixin's are compiled.
    pub fn class(name: &str, anns: Vec<A>, methods: Vec<(&str, &str, Vec<A>)>) -> Vec<u8> {
        let mut cp = Pool::default();
        let this = cp.class(name);
        let sup = cp.class("java/lang/Object");
        let attr = cp.utf("RuntimeInvisibleAnnotations");
        let mut body = Vec::new();
        body.extend(0x0021u16.to_be_bytes());
        body.extend(this.to_be_bytes());
        body.extend(sup.to_be_bytes());
        body.extend(0u16.to_be_bytes()); // interfaces
        body.extend(0u16.to_be_bytes()); // fields
        body.extend((methods.len() as u16).to_be_bytes());
        for (n, d, a) in &methods {
            body.extend(1u16.to_be_bytes());
            body.extend(cp.utf(n).to_be_bytes());
            body.extend(cp.utf(d).to_be_bytes());
            write_attrs(&mut body, &mut cp, attr, a);
        }
        write_attrs(&mut body, &mut cp, attr, &anns);
        let mut out = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 52];
        out.extend(((cp.count + 1) as u16).to_be_bytes());
        out.extend(cp.bytes);
        out.extend(body);
        out
    }

    fn write_attrs(out: &mut Vec<u8>, cp: &mut Pool, attr: u16, anns: &[A]) {
        if anns.is_empty() {
            out.extend(0u16.to_be_bytes());
            return;
        }
        let mut a = Vec::new();
        a.extend((anns.len() as u16).to_be_bytes());
        for x in anns {
            write_ann(&mut a, cp, x);
        }
        out.extend(1u16.to_be_bytes());
        out.extend(attr.to_be_bytes());
        out.extend((a.len() as u32).to_be_bytes());
        out.extend(a);
    }

    fn write_ann(out: &mut Vec<u8>, cp: &mut Pool, a: &A) {
        out.extend(cp.utf(a.0).to_be_bytes());
        out.extend((a.1.len() as u16).to_be_bytes());
        for (k, v) in &a.1 {
            out.extend(cp.utf(k).to_be_bytes());
            write_value(out, cp, v);
        }
    }

    fn write_value(out: &mut Vec<u8>, cp: &mut Pool, v: &V) {
        match v {
            V::S(s) => {
                out.push(b's');
                out.extend(cp.utf(s).to_be_bytes());
            }
            V::I(i) => {
                out.push(b'I');
                out.extend(cp.int(*i).to_be_bytes());
            }
            V::E(t, c) => {
                out.push(b'e');
                out.extend(cp.utf(t).to_be_bytes());
                out.extend(cp.utf(c).to_be_bytes());
            }
            V::C(d) => {
                out.push(b'c');
                out.extend(cp.utf(d).to_be_bytes());
            }
            V::A(a) => {
                out.push(b'@');
                write_ann(out, cp, a);
            }
            V::Arr(items) => {
                out.push(b'[');
                out.extend((items.len() as u16).to_be_bytes());
                for i in items {
                    write_value(out, cp, i);
                }
            }
        }
    }

    #[derive(Default)]
    struct Pool {
        bytes: Vec<u8>,
        count: usize,
        utfs: Vec<(String, u16)>,
    }

    impl Pool {
        fn utf(&mut self, s: &str) -> u16 {
            if let Some((_, i)) = self.utfs.iter().find(|(x, _)| x == s) {
                return *i;
            }
            self.bytes.push(1);
            self.bytes.extend((s.len() as u16).to_be_bytes());
            self.bytes.extend(s.as_bytes());
            self.count += 1;
            self.utfs.push((s.to_string(), self.count as u16));
            self.count as u16
        }
        fn class(&mut self, name: &str) -> u16 {
            let n = self.utf(name);
            self.bytes.push(7);
            self.bytes.extend(n.to_be_bytes());
            self.count += 1;
            self.count as u16
        }
        fn int(&mut self, i: i32) -> u16 {
            self.bytes.push(3);
            self.bytes.extend(i.to_be_bytes());
            self.count += 1;
            self.count as u16
        }
    }
}

#[cfg(test)]
mod tests {
    use super::build::{class, A, V};
    use super::*;

    #[test]
    fn reads_class_and_method_annotations() {
        let b = class(
            "a/b/MyMixin",
            vec![A("Lorg/spongepowered/asm/mixin/Mixin;", vec![("value", V::Arr(vec![V::C("Lbfk;")]))])],
            vec![(
                "onRender",
                "(F)V",
                vec![A(
                    "Lorg/spongepowered/asm/mixin/injection/Inject;",
                    vec![
                        ("method", V::Arr(vec![V::S("render(F)V")])),
                        (
                            "at",
                            V::Arr(vec![V::A(A(
                                "Lorg/spongepowered/asm/mixin/injection/At;",
                                vec![("value", V::S("HEAD")), ("ordinal", V::I(2))],
                            ))]),
                        ),
                        ("cancellable", V::E("Lx;", "Y")),
                    ],
                )],
            )],
        );
        let a = annotations(&b).unwrap();
        assert_eq!(a.name, "a/b/MyMixin");
        assert_eq!(a.annotations[0].get("value").unwrap().items(), [Value::Class("Lbfk;".into())]);
        let m = &a.methods[0];
        assert_eq!((m.name.as_str(), m.desc.as_str()), ("onRender", "(F)V"));
        let at = match &m.annotations[0].get("at").unwrap().items()[0] {
            Value::Ann(a) => a.clone(),
            _ => panic!(),
        };
        assert_eq!(at.get("value"), Some(&Value::Str("HEAD".into())));
        assert_eq!(at.get("ordinal"), Some(&Value::Other));
    }

    #[test]
    fn cut_or_garbage_files_read_as_none() {
        let b = class("x/Y", vec![A("Lq;", vec![("k", V::S("v"))])], vec![]);
        for n in 0..b.len() {
            assert!(annotations(&b[..n]).is_none(), "cut at {n}");
        }
        assert!(annotations(b"not a class").is_none());
        // A nesting deeper than any real annotation is refused instead of recursing on.
        let mut deep = V::S("x");
        for _ in 0..40 {
            deep = V::Arr(vec![deep]);
        }
        let b = class("x/Y", vec![A("Lq;", vec![("k", deep)])], vec![]);
        assert!(annotations(&b).is_none());
    }
}
