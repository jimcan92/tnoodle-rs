// Extra SVG reference data (beyond the 3 fixture SVGs per puzzle): for every registry puzzle, draws the
// solved state plus random walks over getScrambleSuccessors() in a fresh JVM.
// Output lines: "<key>\t<scramble>\t<svg>", with \ newline tab escaped as \\ \n \t.
// From the repo root:
//   scripts/sb ~/.local/opt/jdk-17*/bin/java -Xmx512m -cp "harness/build/classes-upstream:harness/lib/*" \
//     crates/tnoodle/tests/reference/SvgOracle.java [walksPerPuzzle] > /path/to/svg-oracle.txt
//   TNOODLE_SVG_ORACLE=/path/to/svg-oracle.txt scripts/sb cargo test -p tnoodle --test svg_others -- --ignored
import java.util.*;
import org.worldcubeassociation.tnoodle.scrambles.Puzzle;
import org.worldcubeassociation.tnoodle.scrambles.PuzzleRegistry;

class SvgOracle {
    static String esc(String s) {
        return s.replace("\\", "\\\\").replace("\n", "\\n").replace("\t", "\\t");
    }

    public static void main(String[] args) throws Exception {
        int walks = args.length > 0 ? Integer.parseInt(args[0]) : 20;
        for (PuzzleRegistry pr : PuzzleRegistry.values()) {
            Puzzle p = pr.getScrambler();
            String key = p.getShortName();
            Random r = new Random(key.hashCode());
            for (int w = 0; w <= walks; w++) {
                int len = w == 0 ? 0 : 1 + r.nextInt(30);
                Puzzle.PuzzleState state = p.getSolvedState();
                StringBuilder scramble = new StringBuilder();
                for (int i = 0; i < len; i++) {
                    Map<String, ? extends Puzzle.PuzzleState> succ = state.getScrambleSuccessors();
                    List<String> moves = new ArrayList<>(succ.keySet());
                    Collections.sort(moves);
                    String m = moves.get(r.nextInt(moves.size()));
                    state = succ.get(m);
                    if (scramble.length() > 0) scramble.append(' ');
                    scramble.append(m);
                }
                String s = scramble.toString();
                String svg = p.drawScramble(s, null).toString();
                System.out.println(key + "\t" + esc(s) + "\t" + esc(svg));
            }
        }
    }
}
