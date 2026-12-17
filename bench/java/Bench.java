// In-process benchmark of the unmodified upstream tnoodle-lib v0.20.1 (harness/build/classes-upstream).
// Usage: java -Xmx1g -cp bench/build:harness/build/classes-upstream:harness/lib/* Bench <REGISTRY_ENUM> <key> <N> [max-warm-seconds]
//        java ... Bench --startup
// Prints one JSON line (same fields as crates/tnoodle/examples/bench.rs). cold = getScrambler()
// (class loading + table building) + the first generateScramble(); warm = N further
// generateScramble() calls on the same instance, i.e. after the cold call only (JIT keeps
// warming during the loop; no separate warm-up phase is excluded).
import java.nio.file.*;
import java.util.*;
import org.worldcubeassociation.tnoodle.scrambles.Puzzle;
import org.worldcubeassociation.tnoodle.scrambles.PuzzleRegistry;

public class Bench {
    static double peakRssMb() {
        try {
            for (String l : Files.readAllLines(Paths.get("/proc/self/status"))) {
                if (l.startsWith("VmHWM:")) return Long.parseLong(l.trim().split("\\s+")[1]) / 1024.0;
            }
        } catch (Exception e) { }
        return -1;
    }

    public static void main(String[] a) {
        if (a[0].equals("--startup")) {
            System.out.printf(Locale.ROOT, "{\"engine\":\"java-tnoodle\",\"startup\":true,\"peak_rss_mb\":%.1f}%n", peakRssMb());
            return;
        }
        String reg = a[0], key = a[1];
        int n = Integer.parseInt(a[2]);
        double maxMs = (a.length > 3 ? Double.parseDouble(a[3]) : 120) * 1000;

        long t0 = System.nanoTime();
        Puzzle p = PuzzleRegistry.valueOf(reg).getScrambler();
        String first = p.generateScramble();
        double cold = (System.nanoTime() - t0) / 1e6;
        if (first.isEmpty()) throw new RuntimeException("empty scramble");
        if (!p.getShortName().equals(key)) throw new RuntimeException("key mismatch: " + p.getShortName());

        double[] times = new double[n];
        int done = 0;
        long ws = System.nanoTime();
        long sink = 0;
        for (int i = 0; i < n; i++) {
            long s0 = System.nanoTime();
            sink += p.generateScramble().length();
            times[done++] = (System.nanoTime() - s0) / 1e6;
            if ((System.nanoTime() - ws) / 1e6 > maxMs) break;
        }
        double[] t = Arrays.copyOf(times, done);
        double mean = 0;
        for (double x : t) mean += x;
        mean /= Math.max(done, 1);
        Arrays.sort(t);
        double median = done == 0 ? 0 : done % 2 == 1 ? t[done / 2] : (t[done / 2 - 1] + t[done / 2]) / 2;
        System.out.printf(Locale.ROOT,
            "{\"engine\":\"java-tnoodle\",\"key\":\"%s\",\"n_requested\":%d,\"n\":%d,\"cold_ms\":%.3f,\"warm_median_ms\":%.3f,\"warm_mean_ms\":%.3f,\"warm_min_ms\":%.3f,\"warm_max_ms\":%.3f,\"peak_rss_mb\":%.1f,\"sink\":%d}%n",
            key, n, done, cold, median, mean, done > 0 ? t[0] : 0, done > 0 ? t[done - 1] : 0, peakRssMb(), sink);
    }
}
