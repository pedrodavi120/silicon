using Xunit;

namespace Silicon.Tests;

public sealed class StatsTests
{
    [Fact]
    public void Summarize_EmptyOrInvalid_ReturnsNull()
    {
        Assert.Null(BenchStats.Summarize(Array.Empty<double>()));
        Assert.Null(BenchStats.Summarize(new[] { double.NaN, -5.0, double.PositiveInfinity }));
    }

    [Fact]
    public void Summarize_StableSamples_MarksAsStable()
    {
        var s = BenchStats.Summarize(new[] { 100.0, 101.0, 99.5 });
        Assert.NotNull(s);
        Assert.Equal(3, s.Count);
        Assert.Equal(99.5, s.Min);
        Assert.Equal(101.0, s.Max);
        Assert.Equal(100.0, s.Median);
        Assert.True(s.CvPercent < 1.0);
        Assert.True(s.Stable);
    }

    [Fact]
    public void Summarize_UnstableSamples_MarksAsUnstable()
    {
        var s = BenchStats.Summarize(new[] { 100.0, 120.0, 80.0 });
        Assert.NotNull(s);
        Assert.Equal(100.0, s.Median);
        Assert.True(s.CvPercent > 10.0);
        Assert.False(s.Stable);
    }

    [Fact]
    public void Summarize_EvenSampleCount_ComputesAverageMedian()
    {
        var s = BenchStats.Summarize(new[] { 10.0, 20.0, 30.0, 40.0 });
        Assert.NotNull(s);
        Assert.Equal(25.0, s.Median);
    }
}
