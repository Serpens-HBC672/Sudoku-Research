import java.nio.file.Files;
import java.nio.file.Path;
import solver.SudokuSolver;
import sudoku.*;

public class Probe {
    static final String GRID =
        "100000900030007040005000002000006070000010000040308000900000005070800030002000100";

    public static void main(String[] args) throws Exception {
        Options opts = Options.getInstance();
        boolean all = false, templates = false;
        for (String arg : args) {
            switch (arg) {
                case "all" -> all = true;
                case "templates" -> templates = true;
                case "als" -> opts.setAllowAlsInTablingChains(true);
                case "look" -> opts.setAnzTableLookAhead(20);
                case "table" -> opts.setMaxTableEntryLength(5000);
                case "overlap" -> opts.setAllowAlsOverlap(true);
                case "kraken" -> opts.setKrakenMaxFishType(2);
                default -> throw new IllegalArgumentException(arg);
            }
        }
        for (StepConfig step : opts.solverSteps) {
            switch (step.getType()) {
                case BRUTE_FORCE, INCOMPLETE -> step.setEnabled(false);
                case TEMPLATE_SET, TEMPLATE_DEL -> step.setEnabled(templates);
                default -> { if (all) step.setEnabled(true); }
            }
        }
        Sudoku2 board = new Sudoku2();
        board.setSudoku(GRID);
        // Precondition established independently in replay.rs.
        board.setStatus(SudokuStatus.VALID);
        board.setStatusGivens(SudokuStatus.VALID);
        SudokuSolver solver = new SudokuSolver();
        solver.setSudoku(board);
        for (int n = 1; n <= 256; n++) {
            SolutionStep step = solver.getHint(board, false);
            if (step == null || step.getType() == SolutionType.BRUTE_FORCE)
                throw new AssertionError(step);
            System.out.println(n + " " + step.getType().name() + " " + step);
            if (step.getType() == SolutionType.GIVE_UP) {
                StringBuilder out = new StringBuilder();
                int count = 0;
                for (int i = 0; i < 81; i++) {
                    if (board.getValue(i) != GRID.charAt(i) - '0') throw new AssertionError(i);
                    if (board.getValue(i) != 0) out.append('=').append(board.getValue(i));
                    else for (int d = 1; d <= 9; d++) {
                        if (board.isCandidate(i, d)) {
                            out.append(d);
                            count++;
                        }
                    }
                    out.append(i % 9 == 8 ? '\n' : ' ');
                }
                System.out.print(out);
                String file = opts.isAllowAlsInTablingChains() ? "stall.txt" : "default.txt";
                if (!out.toString().strip().equals(Files.readString(Path.of(file)).strip()))
                    throw new AssertionError(file);
                System.out.println("Matched " + count + " candidates");
                System.exit(0);
            }
            solver.doStep(board, step);
        }
        throw new AssertionError("Step limit");
    }
}
