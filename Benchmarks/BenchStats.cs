namespace Silicon;

/// <summary>Resumo estatístico de múltiplas passadas de benchmark.</summary>
public sealed record BenchStatsSummary(
    int Count,
    double Min,
    double Max,
    double Mean,
    double Median,
    double CvPercent,
    bool Stable);

/// <summary>Utilitário estatístico para validar reprodutibilidade de benchmarks (mediana e CV%).</summary>
public static class BenchStats
{
    public const double StabilityThresholdPercent = 3.0;

    public static BenchStatsSummary? Summarize(IEnumerable<double> samples)
    {
        var vals = samples
            .Where(v => double.IsFinite(v) && v >= 0)
            .OrderBy(v => v)
            .ToArray();

        if (vals.Length == 0) return null;

        int n = vals.Length;
        double min = vals[0];
        double max = vals[^1];
        double mean = vals.Average();
        double median = (n & 1) == 1
            ? vals[n / 2]
            : (vals[n / 2 - 1] + vals[n / 2]) * 0.5;

        double cv = 0;
        if (n >= 2 && mean > 0)
        {
            double variance = vals.Sum(v => (v - mean) * (v - mean)) / (n - 1);
            cv = Math.Sqrt(variance) / mean * 100.0;
        }

        return new BenchStatsSummary(n, min, max, mean, median, cv, n >= 2 && cv < StabilityThresholdPercent);
    }
}
