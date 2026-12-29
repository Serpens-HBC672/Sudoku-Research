import sudoku.*;
import solver.*;
import java.util.*;

public class Batch {
    static String snapshot(Sudoku2 board) {
        StringBuilder cells = new StringBuilder();
        for(int i=0; i<81; i++) {
            int bits=0;
            if(board.getValue(i)!=0) bits=512+board.getValue(i);
            else for(int d=1;d<=9;d++) if(board.isCandidate(i,d)) bits |= 1<<(d-1);
            cells.append(Integer.toString(bits+4096,16).substring(1));
        }
        return cells.toString();
    }
    public static void main(String[] args) {
        Options o=Options.getInstance();
        o.setAnzTableLookAhead(20);
        o.setMaxTableEntryLength(5000);
        o.setAllowAlsInTablingChains(true);
        o.setAllowAlsOverlap(true);
        o.setKrakenMaxFishSize(4);
        o.setKrakenMaxFishType(2);
        o.setRestrictChainSize(false);
        int enabled=0;
        for(StepConfig s:o.solverSteps) {
            String k=s.getType().name();
            s.setEnabled(!k.equals("BRUTE_FORCE") && !k.equals("INCOMPLETE"));
            if(s.isEnabled()) { enabled++; System.err.print(k+" "); }
        }
        if(enabled!=90) throw new AssertionError(enabled);
        System.err.println();
        Scanner in=new Scanner(System.in);
        while(in.hasNext()){
            int id=in.nextInt();
            Sudoku2 b=new Sudoku2();
            b.setSudoku(in.next());
            b.setStatus(SudokuStatus.VALID);
            b.setStatusGivens(SudokuStatus.VALID);
            SudokuSolver solver=new SudokuSolver();
            solver.setSudoku(b);
            String end="solved";
            List<String> trace=new ArrayList<>();
            long start=System.nanoTime();
            while(b.getSolvedCellsAnz()<81) {
                SolutionStep s=solver.getHint(b,false);
                if(s==null || s.getType()==SolutionType.GIVE_UP) {
                    end=s==null?"null":"giveup"; break;
                }
                String key=s.getType().name();
                if(key.equals("BRUTE_FORCE")||key.equals("INCOMPLETE")||trace.size()>=729)
                    throw new AssertionError(key);
                solver.doStep(b,s);
                trace.add(key+":"+snapshot(b));
            }
            System.out.println(id+","+end+","+(System.nanoTime()-start)/1000+","+String.join(" ",trace));
        }
        System.exit(0);
    }
}
