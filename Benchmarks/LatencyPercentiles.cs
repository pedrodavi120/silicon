namespace Silicon;

/// <summary>Distribuição de latência em percentis para I/O, rede e frametime.</summary>
public sealed record LatencyPercentilesResult(
    int Count,
    double Min,
    double P50,
    double P95,
    double P99,
    double P99_9,
    double Max,
    double Mean);

/// <summary>Cálculo determinístico de percentis de latência por interpolação linear (método R-7).</summary>
public static class LatencyPercentiles
{
    public static LatencyPercentilesResult? Compute(IEnumerable<double> samples)
    {
        var sorted = samples
            .Where(v => double.IsFinite(v) && v >= 0)
            .OrderBy(v => v)
            .ToArray();

        if (sorted.Length == 0) return null;

        return new LatencyPercentilesResult(
            Count: sorted.Length,
            Min: sorted[0],
            P50: Percentile(sorted, 0.50),
            P95: Percentile(sorted, 0.95),
            P99: Percentile(sorted, 0.99),
            P99_9: Percentile(sorted, 0.999),
            Max: sorted[^1],
            Mean: sorted.Average());
    }

    private static double Percentile(double[] sorted, double p)
    {
        if (sorted.Length == 1) return sorted[0];
        double rank = p * (sorted.Length - 1);
        int lo = (int)Math.Floor(rank);
        int hi = Math.Min(sorted.Length - 1, lo + 1);
        double frac = rank - lo;
        return sorted[lo] + (sorted[hi] - sorted[lo]) * frac;
    }
}
