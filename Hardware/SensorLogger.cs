using System.Globalization;
using System.IO;
using System.Text;
using System.Text.Json;

namespace Silicon;

/// <summary>Amostra individual de sensor com timestamp UTC para análise pós-teste (estilo HWiNFO64).</summary>
public sealed record SensorSample(
    DateTimeOffset TimestampUtc,
    string Hardware,
    string Category,
    string Name,
    double Value,
    string Unit);

/// <summary>
/// Gravador de série temporal de sensores em CSV (RFC 4180) ou JSON Lines (.jsonl).
/// Seguro para escrita concorrente; não gera dados sintéticos.
/// </summary>
public sealed class SensorLogger : IDisposable
{
    private readonly object _gate = new();
    private readonly StreamWriter _writer;
    private readonly bool _jsonLines;
    private bool _headerWritten;
    private bool _disposed;

    public string FilePath { get; }
    public long SamplesWritten { get; private set; }

    public SensorLogger(string filePath, bool jsonLines = false)
    {
        if (string.IsNullOrWhiteSpace(filePath))
            throw new ArgumentException("Caminho de log inválido.", nameof(filePath));

        string? dir = Path.GetDirectoryName(filePath);
        if (!string.IsNullOrEmpty(dir))
            Directory.CreateDirectory(dir);

        FilePath = filePath;
        _jsonLines = jsonLines;
        _writer = new StreamWriter(
            new FileStream(filePath, FileMode.Create, FileAccess.Write, FileShare.Read),
            new UTF8Encoding(false));
    }

    public static string FormatCsvHeader() =>
        "timestamp_utc,hardware,category,name,value,unit";

    public static string FormatCsvRow(SensorSample s) => string.Join(',',
        EscapeCsv(s.TimestampUtc.UtcDateTime.ToString("O", CultureInfo.InvariantCulture)),
        EscapeCsv(s.Hardware),
        EscapeCsv(s.Category),
        EscapeCsv(s.Name),
        s.Value.ToString("G", CultureInfo.InvariantCulture),
        EscapeCsv(s.Unit));

    public static string FormatJsonLine(SensorSample s) => JsonSerializer.Serialize(new
    {
        timestamp_utc = s.TimestampUtc.UtcDateTime.ToString("O", CultureInfo.InvariantCulture),
        hardware = s.Hardware,
        category = s.Category,
        name = s.Name,
        value = s.Value,
        unit = s.Unit
    });

    public void Write(SensorSample sample)
    {
        if (!double.IsFinite(sample.Value)) return;

        lock (_gate)
        {
            ObjectDisposedException.ThrowIf(_disposed, this);
            if (_jsonLines)
            {
                _writer.WriteLine(FormatJsonLine(sample));
            }
            else
            {
                if (!_headerWritten)
                {
                    _writer.WriteLine(FormatCsvHeader());
                    _headerWritten = true;
                }
                _writer.WriteLine(FormatCsvRow(sample));
            }
            SamplesWritten++;
        }
    }

    public void WriteBatch(IEnumerable<SensorSample> samples)
    {
        foreach (var s in samples)
            Write(s);
        Flush();
    }

    public void Flush()
    {
        lock (_gate)
        {
            if (!_disposed) _writer.Flush();
        }
    }

    private static string EscapeCsv(string field)
    {
        if (field.IndexOfAny(new[] { ',', '"', '\r', '\n' }) < 0)
            return field;
        return $"\"{field.Replace("\"", "\"\"")}\"";
    }

    public void Dispose()
    {
        lock (_gate)
        {
            if (_disposed) return;
            _disposed = true;
            _writer.Flush();
            _writer.Dispose();
        }
    }
}
