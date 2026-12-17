// Oracle for tnoodle::java::double_to_string. Prints "<hex bits> <Double.toString>" lines.
// Run: java crates/tnoodle/tests/reference/DoubleToStringOracle.java > crates/tnoodle/src/java/double_to_string_cases.txt
import java.util.Random;

public class DoubleToStringOracle {
    static void p(double d) {
        System.out.println(Long.toHexString(Double.doubleToRawLongBits(d)) + " " + Double.toString(d));
    }
    public static void main(String[] args) {
        double[] specials = {0.0, -0.0, 1.0, -1.0, 0.001, 1.0E-4, 1.0E7, 9999999.0, 99.99999999999999, 0.1, 0.2, 0.3,
            0.1 + 0.2, 2.0E-3, 1.0E23, 2.0E23, 1.0E-5, Double.MAX_VALUE, Double.MIN_VALUE, Double.MIN_NORMAL,
            Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, 0.5, 100.0, 1.0E21, 1.0E22, 123456789012345678.0,
            Math.PI, Math.E, Math.sqrt(2), Math.sqrt(3) / 2, 1.0 / 3, 2.0 / 3, 8.41E21, 5.0E-324, 4.35E-322, 1.0E-320};
        for (double d : specials) p(d);
        Random r = new Random(0x5eedL);
        for (int i = 0; i < 1500; i++) {
            double d = Double.longBitsToDouble(r.nextLong());
            if (!Double.isNaN(d)) p(d);
        }
        for (int i = 0; i < 1500; i++) {
            int e = r.nextInt(40) - 20;
            p((r.nextDouble() - 0.5) * Math.pow(10, e));
        }
        for (int i = 0; i < 1000; i++) {
            p(r.nextInt(200000) / 100.0);
            p(Math.sin(r.nextDouble() * 7) * r.nextInt(300));
            p(r.nextInt(1000) * Math.sqrt(3) / 2);
        }
        for (int e = -330; e <= 310; e++) { p(Math.pow(10, e)); p(2 * Math.pow(10, e)); p(Math.scalb(1.0, e)); }
        for (long v = 1; v < 1L << 62; v = v * 3 + 1) { p((double) v); p((double) -v); }
    }
}
