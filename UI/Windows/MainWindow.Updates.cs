using System.Windows;
using Microsoft.Win32;

namespace Silicon;

public partial class MainWindow
{
    private async void CheckUpdates_Click(object sender, RoutedEventArgs e)
    {
        BtnUpdates.IsEnabled = false;
        BtnUpdates.ToolTip = "Consultando a versão publicada…";
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(30));
        void Cancel(object? sender, EventArgs args) => timeout.Cancel();
        Closed += Cancel;
        try
        {
            var release = await ReleaseUpdate.CheckAsync(timeout.Token);
            timeout.CancelAfter(Timeout.InfiniteTimeSpan);
            if (!IsLoaded) return;
            var current = typeof(MainWindow).Assembly.GetName().Version!;
            if (release.Version <= current)
            {
                MessageBox.Show(this, $"Versão instalada: {current.ToString(3)}. Nenhuma atualização disponível.", "silicon");
                return;
            }

            if (MessageBox.Show(this, $"Versão instalada: {current.ToString(3)}. Disponível: {release.Version}.\n\n" +
                "Baixar e verificar o ZIP portátil? A instalação será manual.", "Atualização disponível",
                MessageBoxButton.YesNo, MessageBoxImage.Question) != MessageBoxResult.Yes) return;

            var dialog = new SaveFileDialog
            {
                FileName = $"silicon-v{release.Version}.zip",
                Filter = "Pacote ZIP|*.zip",
                Title = "Salvar em um novo arquivo",
                OverwritePrompt = false
            };
            if (dialog.ShowDialog(this) != true) return;
            if (System.IO.File.Exists(dialog.FileName))
            {
                MessageBox.Show(this, "O arquivo já existe. Escolha outro nome ao baixar.", "silicon");
                return;
            }
            BtnUpdates.ToolTip = "Baixando e verificando o pacote…";
            timeout.CancelAfter(TimeSpan.FromMinutes(10));
            await release.DownloadAsync(dialog.FileName, timeout.Token);
            if (IsLoaded) MessageBox.Show(this, "SHA-256 conferido. Feche o silicon e extraia o ZIP em uma nova pasta.", "silicon");
        }
        catch (Exception ex)
        {
            if (IsLoaded) MessageBox.Show(this, $"Não foi possível concluir a atualização.\n{ex.Message}",
                "silicon", MessageBoxButton.OK, MessageBoxImage.Warning);
        }
        finally
        {
            Closed -= Cancel;
            BtnUpdates.IsEnabled = true;
            BtnUpdates.ToolTip = "Verificar atualizações";
        }
    }
}
