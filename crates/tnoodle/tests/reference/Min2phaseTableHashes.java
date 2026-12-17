// Read-only upstream oracle. Run with scripts/sb java -XX:-UsePerfData -cp
// harness/build/classes-upstream crates/tnoodle/tests/reference/Min2phaseTableHashes.java
import java.lang.reflect.*;
import cs.min2phase.Search;
class Min2phaseTableHashes {
    static long hash(long h, Object value) {
        if (value.getClass().isArray()) {
            for (int i=0; i<Array.getLength(value); i++) h=hash(h,Array.get(value,i));
            return h;
        }
        int n=value instanceof Character ? (Character)value : ((Number)value).intValue();
        for(int shift=24;shift>=0;shift-=8) {h^=(n>>>shift)&255;h*=0x100000001b3L;}
        return h;
    }
    public static void main(String[] args) throws Exception {
        long start=System.nanoTime(); Search.init();
        System.out.println("init_ms "+(System.nanoTime()-start)/1000000.0);
        Class<?> c=Class.forName("cs.min2phase.CoordCube");
        for(String name:new String[]{"UDSliceMove","UDSliceConj","TwistMove","FlipMove","CPermMove","EPermMove","MPermMove","MPermConj","CCombPMove","CCombPConj","UDSliceTwistPrun","UDSliceFlipPrun","TwistFlipPrun","MCPermPrun","EPermCCombPPrun"}) {
            Field f=c.getDeclaredField(name);f.setAccessible(true);
            System.out.printf("%s %016x%n",name,hash(0xcbf29ce484222325L,f.get(null)));
        }
    }
}
