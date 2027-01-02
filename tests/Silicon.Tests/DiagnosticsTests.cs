using System.IO;
using Xunit;

namespace Silicon.Tests;

public class DiagnosticsTests
{
    [Fact]
    public void NativeEngineSupportsMemoryWorkloadsWhenInstalled()
    {
        if (!RustEngine.IsAvailable && Environment.GetEnvironmentVariable("SILICON_REQUIRE_ENGINE") != "1") return;
        Assert.True(RustEngine.IsAvailable);
        Assert.True(RustEngine.TryRunRamMultiPatternPass(new long[8192], out var report));
        Assert.Equal(0UL, report.TotalErrors);
        Assert.True(RustEngine.TryMeasureLatencyNs(65536, 100000, default, out double ns));
        Assert.True(double.IsFinite(ns) && ns > 0);
    }

    [Fact]
    public void ReadsWindowsCpuSetsAndSystemLog()
    {
        Assert.NotEmpty(CpuClass.Read());
        Assert.InRange(MainWindow.ReadShutdownEvents().Count, 0, 20);
    }

    [Fact]
    public void PreservesGroupAndSkipsUnknownRecordTypes()
    {
        var data = new byte[40];
        data[0] = 8;
        data[4] = 1;
        data[8] = 32;
        data[20] = 2;
        data[22] = 4;
        data[23] = 3;
        data[26] = 1;
        data[28] = 7;
        Assert.Equal(new CpuClass(2, 3, 4, 1, 7), Assert.Single(CpuClass.Parse(data)));
        Assert.Throws<InvalidDataException>(() => CpuClass.Parse(data[..39]));
        Assert.Throws<InvalidDataException>(() => CpuClass.Parse(new byte[8]));
    }
}
