/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import java.awt.Color;
import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.awt.geom.Ellipse2D;
import java.awt.geom.Path2D;
import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import java.io.DataOutputStream;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import javax.imageio.ImageIO;

/**
 * Draws every icon of the Stein Client from one vector shape, the Stein "S": the app icon (white S on a dark
 * disc) as PNG and Windows .ico, and the bare S as PNG for the interface. Each size is drawn on its own, never
 * scaled from a larger image, so the small ones stay sharp. The interface does not use an SVG because the WebView
 * smooths vector edges with only a few shades, and the diagonals of the S come out jagged.
 *
 * <p>Usage, from the repository's root: {@code java tools/MakeIcons.java}
 */
public class MakeIcons {

    /** The outline of the S, clockwise from the top. All its edges are straight. */
    private static final double[][] S = {
        {615, 296}, {861, 461}, {728, 563}, {557, 452}, {557, 600}, {633, 558}, {798, 666}, {798, 874}, {615, 997},
        {374, 833}, {504, 750}, {622.5, 823}, {622.5, 682}, {556, 720}, {417.5, 628}, {417.5, 472.5}, {380, 447.5},
    };

    private static final double CENTER_X = (374 + 861) / 2.0;
    private static final double CENTER_Y = (296 + 997) / 2.0;
    private static final double HEIGHT = 997 - 296;

    /** Height of the S in the icon, as a fraction of the disc. */
    private static final double FILL = 0.74;

    private static final Color DISC = new Color(0x0A0614);
    private static final int[] ICO_SIZES = {16, 20, 24, 32, 40, 48, 64, 96, 128, 256};

    public static void main(String[] args) throws IOException {
        png(1024, "assets/icon.png");
        png(512, "launcher/icons/icon.png");
        png(256, "launcher/icons/128x128@2x.png");
        png(128, "launcher/icons/128x128.png");
        png(32, "launcher/icons/32x32.png");
        ico("launcher/icons/icon.ico");
        for (int size : new int[] {16, 42}) {
            for (int percent : new int[] {100, 125, 150, 175, 200, 300}) {
                int pixels = (int) Math.round(size * percent / 100.0);
                ImageIO.write(draw(pixels, false), "png", new File("ui/src/assets/s/" + size + "@" + percent + ".png"));
            }
        }
    }

    private static BufferedImage draw(int size) {
        return draw(size, true);
    }

    /** The S on its disc, or the bare S as tall as the image. */
    private static BufferedImage draw(int size, boolean disc) {
        BufferedImage image = new BufferedImage(size, size, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = image.createGraphics();
        g.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
        g.setRenderingHint(RenderingHints.KEY_STROKE_CONTROL, RenderingHints.VALUE_STROKE_PURE);
        if (disc) {
            g.setColor(DISC);
            g.fill(new Ellipse2D.Double(0, 0, size, size));
        }
        double scale = size * (disc ? FILL : 1) / HEIGHT;
        Path2D path = new Path2D.Double();
        for (int i = 0; i < S.length; i++) {
            double x = size / 2.0 + (S[i][0] - CENTER_X) * scale;
            double y = size / 2.0 + (S[i][1] - CENTER_Y) * scale;
            if (i == 0) {
                path.moveTo(x, y);
            } else {
                path.lineTo(x, y);
            }
        }
        path.closePath();
        g.setColor(Color.WHITE);
        g.fill(path);
        g.dispose();
        return image;
    }

    private static void png(int size, String file) throws IOException {
        ImageIO.write(draw(size), "png", new File(file));
    }

    /** A Windows icon with PNG entries. */
    private static void ico(String file) throws IOException {
        List<byte[]> pngs = new ArrayList<>();
        for (int size : ICO_SIZES) {
            ByteArrayOutputStream b = new ByteArrayOutputStream();
            ImageIO.write(draw(size), "png", b);
            pngs.add(b.toByteArray());
        }
        try (DataOutputStream out = new DataOutputStream(Files.newOutputStream(Path.of(file)))) {
            le16(out, 0);
            le16(out, 1);
            le16(out, ICO_SIZES.length);
            int offset = 6 + 16 * ICO_SIZES.length;
            for (int i = 0; i < ICO_SIZES.length; i++) {
                out.writeByte(ICO_SIZES[i]); // 256 is written as 0, as the format asks
                out.writeByte(ICO_SIZES[i]);
                out.writeByte(0);
                out.writeByte(0);
                le16(out, 1);
                le16(out, 32);
                le32(out, pngs.get(i).length);
                le32(out, offset);
                offset += pngs.get(i).length;
            }
            for (byte[] png : pngs) {
                out.write(png);
            }
        }
    }

    private static void le16(DataOutputStream o, int v) throws IOException {
        o.writeByte(v & 255);
        o.writeByte(v >> 8 & 255);
    }

    private static void le32(DataOutputStream o, int v) throws IOException {
        le16(o, v & 0xFFFF);
        le16(o, v >>> 16);
    }
}
