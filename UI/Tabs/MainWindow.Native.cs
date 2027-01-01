using System.Globalization;
using System.IO;
using System.Windows;
using Microsoft.Win32;

namespace Silicon;

/// <summary>Integração da UI com SensorLogger (CSV UTC) e os novos kernels do motor nativo Rust.</summary>
public partial class MainWindow
{
    private void BtnExportSensorsCsv_Click(object sender, RoutedEventArgs e)
    {
        var rows = SensorGrid.Items.OfType<SensorRow>().ToArray();
        if (rows.Length == 0)
        {
            MessageBox.Show(this, "Nenhum sensor disponível para exportar no momento.", "silicon",
                MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        var dlg = new SaveFileDialog
        {
            Title = "Exportar sensores (CSV UTC)",
            Filter = "CSV (*.csv)|*.csv|JSON Lines (*.jsonl)|*.jsonl",
            FileName = $"silicon-sensores-{DateTime.UtcNow:yyyyMMdd-HHmmss}.csv",
            InitialDirectory = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments)
        };
        if (dlg.ShowDialog(this) != true) return;

        bool jsonLines = dlg.FileName.EndsWith(".jsonl", StringComparison.OrdinalIgnoreCase);
        var now = DateTimeOffset.UtcNow;
        var samples = rows
            .Select(r => ParseSensorRow(now, r))
            .Where(s => s is not null)
            .Cast<SensorSample>()
            .ToArray();

        if (samples.Length == 0)
        {
            MessageBox.Show(this, "Nenhuma leitura numérica válida encontrada nos sensores visíveis.", "silicon",
                MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        try
        {
            using var logger = new SensorLogger(dlg.FileName, jsonLines);
            logger.WriteBatch(samples);
            StatusText.Text = $"Exportado: {logger.SamplesWritten} leituras em {Path.GetFileName(dlg.FileName)}";
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, $"Falha ao exportar sensores: {ex.Message}", "silicon",
                MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }

    private static SensorSample? ParseSensorRow(DateTimeOffset timestampUtc, SensorRow row)
    {
        if (string.IsNullOrWhiteSpace(row.Value)) return null;
        string trimmed = row.Value.Trim();
        int split = 0;
        while (split < trimmed.Length && (char.IsDigit(trimmed[split]) || trimmed[split] is '.' or ',' or '-' or '+'))
            split++;
        if (split == 0) return null;

        string numPart = trimmed[..split].Replace(',', '.');
        if (!double.TryParse(numPart, NumberStyles.Float, CultureInfo.InvariantCulture, out double value) || !double.IsFinite(value))
            return null;

        string unit = trimmed[split..].Trim();
        return new SensorSample(timestampUtc, row.Hardware, row.Category, row.Name, value, unit);
    }

    private async void BtnNativeWorkloads_Click(object sender, RoutedEventArgs e)
    {
        if (!RustEngine.IsAvailable)
        {
            NativeEngineStatus.Text = "Sem sinal: silicon_engine.dll indisponível (usando fallback C# nos benchmarks padrão).";
            NativeWorkloadsOutput.Text = "";
            return;
        }

        BtnNativeWorkloads.IsEnabled = false;
        NativeEngineStatus.Text = $"Executando via silicon-engine v{RustEngine.Version}…";
        NativeWorkloadsOutput.Text = "";

        try
        {
            var result = await Task.Run(() =>
            {
                bool okW = RustEngine.TryRunWorkloads(out var w);
                bool okIc = RustEngine.TryMeasureInterCoreLatencyNs(100_000, CancellationToken.None, out double icNs);
                return (okW, w, okIc, icNs);
            });

            if (!result.okW)
            {
                NativeEngineStatus.Text = "Falha ao executar workloads no motor nativo.";
                return;
            }

            NativeEngineStatus.Text = $"Concluído via silicon-engine v{RustEngine.Version}";
            NativeWorkloadsOutput.Text =
                $"SHA-256:    {result.w.Sha256MBs:F1} MB/s\n" +
                $"Compressão: {result.w.CompressionMBs:F1} MB/s\n" +
                $"GEMM FP32:  {result.w.GemmGflops:F2} GFLOP/s\n" +
                $"Parsing KV: {result.w.ParseRecordsPerSec:F0} reg/s\n" +
                $"Inter-core: {(result.okIc ? $"{result.icNs:F1} ns" : "Sem sinal")}";
        }
        catch (Exception ex)
        {
            NativeEngineStatus.Text = $"Erro: {ex.Message}";
        }
        finally
        {
            BtnNativeWorkloads.IsEnabled = true;
        }
    }
}
