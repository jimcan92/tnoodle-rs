// Read-only oracle for the golden table hashes in puzzle_222.rs.
// From the repo root, with the existing upstream harness classes:
// scripts/sb "$JAVA_HOME/bin/java" -XX:-UsePerfData -cp harness/build/classes-upstream \
//   crates/tnoodle/tests/reference/TwoByTwoTableHashes.java
import java.lang.reflect.Field;
import org.worldcubeassociation.tnoodle.puzzle.TwoByTwoSolver;

class TwoByTwoTableHashes {
    private static long hash(Object table) {
        long hash = 0xcbf29ce484222325L;
        int[][] rows = table instanceof int[][] ? (int[][]) table : new int[][] {(int[]) table};
        for (int[] row : rows) {
            for (int value : row) {
                for (int shift = 24; shift >= 0; shift -= 8) {
                    hash ^= (value >>> shift) & 255;
                    hash *= 0x100000001b3L;
                }
            }
        }
        return hash;
    }
    public static void main(String[] args) throws Exception {
        for (String name : new String[] {"movePerm", "moveOrient", "prunPerm", "prunOrient"}) {
            Field field = TwoByTwoSolver.class.getDeclaredField(name);
            field.setAccessible(true);
            System.out.printf("%s %016x%n", name, hash(field.get(null)));
        }
    }
}
