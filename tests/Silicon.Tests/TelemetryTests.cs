using System.IO;
using System.Text.Json;
using Xunit;

namespace Silicon.Tests;

public sealed class TelemetryTests
{
    [Fact]
    public void SensorLogger_Csv_WritesHeaderAndEscapesCommasAndQuotes()
    {
        string path = Path.Combine(Path.GetTempPath(), $"silicon_test_{Guid.NewGuid():N}.csv");
        try
        {
            var ts = new DateTimeOffset(2026, 12, 31, 21, 0, 0, TimeSpan.Zero);
            using (var logger = new SensorLogger(path, jsonLines: false))
            {
                logger.Write(new SensorSample(ts, "CPU, \"Main\"", "Temp", "Package", 62.5, "C"));
                Assert.Equal(1, logger.SamplesWritten);
            }

            string[] lines = File.ReadAllLines(path);
            Assert.Equal(2, lines.Length);
            Assert.Equal("timestamp_utc,hardware,category,name,value,unit", lines[0]);
            Assert.Contains("\"CPU, \"\"Main\"\"\"", lines[1]);
            Assert.Contains("62.5", lines[1]);
        }
        finally
        {
            if (File.Exists(path)) File.Delete(path);
        }
    }

    [Fact]
    public void SensorLogger_JsonLines_WritesValidUtcRecordAndSkipsNaN()
    {
        string path = Path.Combine(Path.GetTempPath(), $"silicon_test_{Guid.NewGuid():N}.jsonl");
        try
        {
            var ts = new DateTimeOffset(2026, 12, 31, 21, 0, 0, TimeSpan.Zero);
            using (var logger = new SensorLogger(path, jsonLines: true))
            {
                logger.Write(new SensorSample(ts, "GPU", "Power", "Board", double.NaN, "W"));
                logger.Write(new SensorSample(ts, "GPU", "Power", "Board", 185.2, "W"));
                Assert.Equal(1, logger.SamplesWritten);
            }

            string[] lines = File.ReadAllLines(path);
            Assert.Single(lines);
            using var doc = JsonDocument.Parse(lines[0]);
            Assert.Equal("GPU", doc.RootElement.GetProperty("hardware").GetString());
            Assert.Equal(185.2, doc.RootElement.GetProperty("value").GetDouble());
            Assert.EndsWith("Z", doc.RootElement.GetProperty("timestamp_utc").GetString());
        }
        finally
        {
            if (File.Exists(path)) File.Delete(path);
        }
    }

    [Fact]
    public void LatencyPercentiles_EmptyOrInvalid_ReturnsNull()
    {
        Assert.Null(LatencyPercentiles.Compute(Array.Empty<double>()));
        Assert.Null(LatencyPercentiles.Compute(new[] { double.NaN, -1.0, double.PositiveInfinity }));
    }

    [Fact]
    public void LatencyPercentiles_ComputesExpectedMonotonicValues()
    {
        var samples = Enumerable.Range(1, 1000).Select(i => (double)i);
        var r = LatencyPercentiles.Compute(samples);
        Assert.NotNull(r);
        Assert.Equal(1000, r.Count);
        Assert.Equal(1.0, r.Min);
        Assert.Equal(1000.0, r.Max);
        Assert.True(r.P50 <= r.P95 && r.P95 <= r.P99 && r.P99 <= r.P99_9 && r.P99_9 <= r.Max);
        Assert.InRange(r.P50, 500.0, 501.0);
        Assert.InRange(r.P99, 989.0, 991.0);
    }
}
