import sudoku.*;
import solver.*;
import java.util.ArrayList;
import java.util.List;
import java.util.Scanner;
import java.util.StringJoiner;

/** Input: preverified unique puzzles, one ID and one 81-digit grid per line. */
public class Batch {
    public static void main(String[] args) {
        Options options = Options.getInstance();
        for (StepConfig step : options.solverSteps) {
            String key = step.getType().name();
            if (key.equals("BRUTE_FORCE") || key.equals("INCOMPLETE")) {
                step.setEnabled(false);
            } else if (args.length > 0) {
                step.setEnabled(true);
            }
            if (step.isEnabled()) System.err.print(key + " ");
        }
        Scanner input = new Scanner(System.in);
        while (input.hasNext()) {
            int id = input.nextInt();
            Sudoku2 board = new Sudoku2();
            board.setSudoku(input.next());
            board.setStatus(SudokuStatus.VALID);
            board.setStatusGivens(SudokuStatus.VALID);
            SudokuSolver solver = new SudokuSolver();
            solver.setSudoku(board);
            long start = System.nanoTime();
            List<String> trace = new ArrayList<>();
            String end = "solved";
            while (board.getSolvedCellsAnz() < 81) {
                SolutionStep step = solver.getHint(board, false);
                if (step == null || step.getType() == SolutionType.GIVE_UP) {
                    end = step == null ? "null" : "giveup";
                    break;
                }
                String key = step.getType().name();
                if (key.equals("BRUTE_FORCE") || key.equals("INCOMPLETE") || trace.size() >= 729) {
                    throw new IllegalStateException("Unexpected step on " + id);
                }
                trace.add(key);
                solver.doStep(board, step);
            }
            long us = (System.nanoTime() - start) / 1000;
            String grid = "";
            StringJoiner masks = new StringJoiner(" ");
            for (int i = 0; i < 81; i++) {
                grid += board.getValue(i);
                int mask = 0;
                if (board.getValue(i) == 0) {
                    for (int d = 1; d <= 9; d++) {
                        if (board.isCandidate(i, d)) mask |= 1 << (d - 1);
                    }
                }
                masks.add(Integer.toString(mask));
            }
            System.out.println(id + "," + end + "," + us + "," + grid + "," + masks + "," + String.join(" ", trace));
        }
        System.exit(0);
    }
}
