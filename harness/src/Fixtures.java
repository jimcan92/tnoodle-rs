// Reference fixture generator for tnoodle-rs.
// Runs the original tnoodle-lib (GPL-3.0, (c) the TNoodle authors) with fixed seeds
// and writes the outputs as JSON files that the Rust port must match exactly.
//
// Usage: java -cp build/classes:lib/* Fixtures <outDir> rng
//        java -cp build/classes:lib/* Fixtures <outDir> scrambles <PUZZLE_ENUM> <count> [svgCount]
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;
import java.util.*;

import org.worldcubeassociation.tnoodle.scrambles.Puzzle;
import org.worldcubeassociation.tnoodle.scrambles.PuzzleRegistry;

public class Fixtures {
    static String q(String s) {
        StringBuilder b = new StringBuilder("\"");
        for (char c : s.toCharArray()) {
            switch (c) {
                case '"': b.append("\\\""); break;
                case '\\': b.append("\\\\"); break;
                case '\n': b.append("\\n"); break;
                case '\r': b.append("\\r"); break;
                case '\t': b.append("\\t"); break;
                default:
                    if (c < 0x20) b.append(String.format("\\u%04x", (int) c));
                    else b.append(c);
            }
        }
        return b.append('"').toString();
    }

    static String seedName(int i) { return "tnoodle-rs-" + i; }

    static void write(File f, String s) throws IOException {
        f.getParentFile().mkdirs();
        try (Writer w = new OutputStreamWriter(new FileOutputStream(f), StandardCharsets.UTF_8)) {
            w.write(s);
        }
    }

    // RNG fixtures: SHA1PRNG seeded via setSeed(seed.getBytes()) before first use,
    // exactly as Puzzle.generateSeededScramble does, plus java.util.Random(long).
    static void rng(File out) throws IOException {
        StringBuilder b = new StringBuilder("{\n\"sha1prng\": [\n");
        String[] seeds = {"", "a", "tnoodle-rs-0", "tnoodle-rs-1", "hello world",
            "a much longer seed string that is longer than one sha1 block of sixty-four bytes, ok?"};
        for (int s = 0; s < seeds.length; s++) {
            String seed = seeds[s];
            b.append("{\"seed\": ").append(q(seed));
            SecureRandom r = Puzzle.getSecureRandom();
            r.setSeed(seed.getBytes());
            byte[] bytes = new byte[100];
            r.nextBytes(bytes);
            b.append(", \"bytes100\": [");
            for (int i = 0; i < bytes.length; i++) b.append(i > 0 ? "," : "").append(bytes[i] & 0xff);
            b.append("]");
            // mixed calls continue from the same stream
            b.append(", \"mixed\": [");
            int[] bounds = {2, 3, 6, 7, 12, 18, 1000, 1 << 20, 2147483647};
            for (int i = 0; i < 60; i++) {
                if (i > 0) b.append(",");
                int k = i % 6;
                if (k == 0) b.append("{\"op\":\"nextInt\",\"v\":").append(r.nextInt()).append("}");
                else if (k == 1) { int bd = bounds[i % bounds.length]; b.append("{\"op\":\"nextIntBound\",\"bound\":").append(bd).append(",\"v\":").append(r.nextInt(bd)).append("}"); }
                else if (k == 2) b.append("{\"op\":\"nextLong\",\"v\":\"").append(r.nextLong()).append("\"}");
                else if (k == 3) b.append("{\"op\":\"nextBoolean\",\"v\":").append(r.nextBoolean()).append("}");
                else if (k == 4) b.append("{\"op\":\"nextDoubleBits\",\"v\":\"").append(Double.doubleToLongBits(r.nextDouble())).append("\"}");
                else { int bd = bounds[(i * 7) % bounds.length]; b.append("{\"op\":\"nextIntBound\",\"bound\":").append(bd).append(",\"v\":").append(r.nextInt(bd)).append("}"); }
            }
            b.append("]}").append(s + 1 < seeds.length ? ",\n" : "\n");
        }
        b.append("],\n\"java_random\": [\n");
        long[] lseeds = {0L, 1L, 42L, -7L, 123456789012345L};
        for (int s = 0; s < lseeds.length; s++) {
            Random r = new Random(lseeds[s]);
            b.append("{\"seed\": \"").append(lseeds[s]).append("\", \"mixed\": [");
            int[] bounds = {2, 3, 6, 7, 12, 18, 1000, 1 << 20, 2147483647};
            for (int i = 0; i < 60; i++) {
                if (i > 0) b.append(",");
                int k = i % 5;
                if (k == 0) b.append("{\"op\":\"nextInt\",\"v\":").append(r.nextInt()).append("}");
                else if (k == 1) { int bd = bounds[i % bounds.length]; b.append("{\"op\":\"nextIntBound\",\"bound\":").append(bd).append(",\"v\":").append(r.nextInt(bd)).append("}"); }
                else if (k == 2) b.append("{\"op\":\"nextLong\",\"v\":\"").append(r.nextLong()).append("\"}");
                else if (k == 3) b.append("{\"op\":\"nextBoolean\",\"v\":").append(r.nextBoolean()).append("}");
                else b.append("{\"op\":\"nextDoubleBits\",\"v\":\"").append(Double.doubleToLongBits(r.nextDouble())).append("\"}");
            }
            b.append("]}").append(s + 1 < lseeds.length ? ",\n" : "\n");
        }
        b.append("]\n}\n");
        write(new File(out, "rng.json"), b.toString());
    }

    // Scramble fixtures: one seeded scramble per seed "tnoodle-rs-<i>", plus a
    // 5-scramble batch from one seed (tests RNG continuation across scrambles),
    // plus SVG drawings of the first svgCount scrambles.
    static void scrambles(File out, String which, int count, int svgCount) throws Exception {
        PuzzleRegistry pr = PuzzleRegistry.valueOf(which);
        Puzzle p = pr.getScrambler();
        StringBuilder b = new StringBuilder("{\n");
        b.append("\"registry\": ").append(q(which)).append(",\n");
        b.append("\"shortName\": ").append(q(p.getShortName())).append(",\n");
        b.append("\"longName\": ").append(q(p.getLongName())).append(",\n");
        b.append("\"seeded\": [\n");
        List<String> firsts = new ArrayList<>();
        for (int i = 0; i < count; i++) {
            String s = p.generateSeededScramble(seedName(i));
            firsts.add(s);
            b.append("{\"seed\": ").append(q(seedName(i))).append(", \"scramble\": ").append(q(s)).append("}")
             .append(i + 1 < count ? ",\n" : "\n");
        }
        b.append("],\n\"batch\": {\"seed\": \"tnoodle-rs-batch\", \"scrambles\": [");
        String[] batch = p.generateSeededScrambles("tnoodle-rs-batch", 5);
        for (int i = 0; i < batch.length; i++) b.append(i > 0 ? ", " : "").append(q(batch[i]));
        b.append("]},\n\"svg\": [\n");
        int n = Math.min(svgCount, firsts.size());
        for (int i = 0; i < n; i++) {
            String svg = p.drawScramble(firsts.get(i), null).toString();
            b.append("{\"scramble\": ").append(q(firsts.get(i))).append(", \"svg\": ").append(q(svg)).append("}")
             .append(i + 1 < n ? ",\n" : "\n");
        }
        b.append("]\n}\n");
        write(new File(out, "scrambles/" + p.getShortName() + ".json"), b.toString());
    }

    // Multi-blind fixtures, modelled on the TNoodle server (PuzzleData.generateEfficientScrambles +
    // WCIFScrambleMatcher): one RNG, a stream of 333ni scrambles with duplicates dropped (.distinct()),
    // the first attempts*cubes taken, split per attempt and joined with "\n".
    // Seeded variant: SHA1PRNG seeded with the seed string before first use (like generateSeededScrambles).
    static void mbld(File out) throws Exception {
        Puzzle p = PuzzleRegistry.THREE_NI.getScrambler();
        int[][] cases = {{1, 2}, {3, 5}, {1, 20}, {2, 1}};
        StringBuilder b = new StringBuilder("{\n\"puzzle\": \"333ni\",\n\"cases\": [\n");
        for (int c = 0; c < cases.length; c++) {
            int attempts = cases[c][0], cubes = cases[c][1];
            String seed = "tnoodle-rs-mbld-" + c;
            SecureRandom r = Puzzle.getSecureRandom();
            r.setSeed(seed.getBytes());
            LinkedHashSet<String> seen = new LinkedHashSet<>();
            while (seen.size() < attempts * cubes) seen.add(p.generateWcaScramble(r));
            List<String> all = new ArrayList<>(seen);
            b.append("{\"seed\": ").append(q(seed)).append(", \"attempts\": ").append(attempts)
             .append(", \"cubes\": ").append(cubes).append(", \"scrambles\": [");
            for (int a = 0; a < attempts; a++) {
                b.append(a > 0 ? ", " : "").append(q(String.join("\n", all.subList(a * cubes, (a + 1) * cubes))));
            }
            b.append("]}").append(c + 1 < cases.length ? ",\n" : "\n");
        }
        b.append("]\n}\n");
        write(new File(out, "mbld.json"), b.toString());
    }

    public static void main(String[] args) throws Exception {
        File out = new File(args[0]);
        if (args[1].equals("rng")) rng(out);
        else if (args[1].equals("mbld")) mbld(out);
        else if (args[1].equals("scrambles")) scrambles(out, args[2], Integer.parseInt(args[3]), args.length > 4 ? Integer.parseInt(args[4]) : 3);
        else throw new IllegalArgumentException(args[1]);
    }
}
