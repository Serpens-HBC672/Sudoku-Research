using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using Sudoku.Analytics;
using Sudoku.Analytics.StepSearchers;
using Sudoku.Concepts;
using System.Diagnostics;
using System.Text;
using System.Text.Json;

static void Emit(object item)
{
    Console.WriteLine(JsonSerializer.Serialize(item));
    Console.Out.Flush();
}
static string Snap(Grid grid)
{
    var sb = new StringBuilder(243);
    for (int c = 0; c < 81; c++)
    {
        int value = grid.GetState(c) == CellState.Empty ? grid.GetCandidates(c) : 513 + grid.GetDigit(c);
        sb.Append(value.ToString("x3"));
    }
    return sb.ToString();
}
static object[] Actions(Step step)
    => step.Conclusions.Span.ToArray()
        .Select(c => (object)new { type = c.ConclusionType.ToString(), cell = c.Cell, digit = c.Digit + 1 })
        .ToArray();
static int? Rating(Step s)
{
    try { return s.Difficulty; } catch { return null; }
}
if (args.Length != 3 || !int.TryParse(args[0], out var id) || args[1].Length != 81 ||
    !int.TryParse(args[2], out var timeoutSeconds) || timeoutSeconds < 1)
{
    Console.Error.WriteLine("usage: SSHarness id grid timeout_seconds");
    return 2;
}
var puzzle = Grid.Parse(args[1].Replace('0','.'));
var state = puzzle;
var analyzer = Analyzer.AllIn;
var allSearchers = analyzer.ResultStepSearchers.Span.ToArray();
var chosen = allSearchers.Where(s => s is not BruteForceStepSearcher).ToArray();
if (chosen.Length == 0 || allSearchers.Length != chosen.Length + 1)
    throw new InvalidOperationException("Expected exactly one explicit brute-force searcher to be removed");
analyzer.StepSearchers = chosen;
analyzer.RandomizedChoosing = false;
analyzer.IsFullApplying = false;
var names = analyzer.ResultStepSearchers.Span.ToArray().Select(s => s.GetType().Name).ToArray();
if (names.Any(n => n.Contains("BruteForce", StringComparison.Ordinal))) throw new Exception("brute force still enabled");
var sw = Stopwatch.StartNew();
var before = new List<string>();
var count = 0;
Emit(new { kind = "start", id, puzzle = args[1], mode = "AllIn", version = typeof(Analyzer).Assembly.GetName().Version?.ToString(), searchers = names, initial = Snap(state) });
analyzer.StepFound += (_, ev) =>
{
    var step = ev.Step;
    if (step.Code.ToString().Contains("BruteForce", StringComparison.Ordinal)) throw new Exception("Unexpected brute force");
    var pre = Snap(state);
    before.Add(pre);
    foreach (var c in step.Conclusions.Span) state.Apply(c);
    count++;
    Emit(new { kind = "step", n = count, technique = step.Code.ToString(), rating = Rating(step), conclusions = Actions(step), before = pre, after = Snap(state) });
};
using var cts = new CancellationTokenSource(TimeSpan.FromSeconds(timeoutSeconds));
try
{
    var result = analyzer.Analyze(puzzle, cancellationToken: cts.Token);
    if (result.IsPartiallySolved)
    {
        var grids = result.GridsSpan;
        if (grids.Length != before.Count || result.StepsSpan.Length != before.Count)
            throw new Exception("Trace length mismatch");
        for (int i = 0; i < grids.Length; i++)
            if (Snap(grids[i]) != before[i]) throw new Exception("Replay snapshot mismatch at " + i);
    }
    object? wrong = null;
    if (result.UnhandledException is WrongStepException e)
        wrong = new { technique = e.WrongStep.Code.ToString(), rating = Rating(e.WrongStep), conclusions = Actions(e.WrongStep), before = Snap(e.InvalidGrid) };
    string status = result.IsSolved ? "solved" : result.FailedReason switch
    {
        FailedReason.AnalyzerGiveUp => "giveup",
        FailedReason.UserCancelled => "timeout",
        FailedReason.WrongStep => "wrong_step",
        _ => result.FailedReason.ToString()
    };
    if (result.IsSolved && Snap(result.Solution) != Snap(state)) throw new Exception("Solution/replay mismatch");
    Emit(new { kind = "end", id, status, steps = count, elapsed_ms = sw.ElapsedMilliseconds,
        final = Snap(state), wrong, failure = result.UnhandledException?.GetType().Name,
        error = result.UnhandledException is WrongStepException ? null : result.UnhandledException?.Message });
    return 0;
}
catch (Exception e)
{
    Emit(new { kind = "end", id, status = "harness_error", steps = count, elapsed_ms = sw.ElapsedMilliseconds, final = Snap(state), failure = e.GetType().Name, error = e.Message });
    return 1;
}
