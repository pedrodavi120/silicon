using System.Diagnostics.Eventing.Reader;
using System.Windows;
using System.Windows.Controls;

namespace Silicon;

public partial class MainWindow
{
    private void OpenStorage_Click(object sender, RoutedEventArgs e) => OpenSettingsPage("ms-settings:storagesense");
    private void OpenApps_Click(object sender, RoutedEventArgs e) => OpenSettingsPage("ms-settings:appsfeatures");

    private void OpenSettingsPage(string page)
    {
        try
        {
            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(page) { UseShellExecute = true })?.Dispose();
        }
        catch (Exception ex) { MessageBox.Show(this, ex.Message, "Configurações do Windows indisponíveis"); }
    }

    private void CpuClasses_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            var summary = CpuClass.Describe(CpuClass.Read());
            MessageBox.Show(this, (summary.Length == 0 ? "Sem dados de CPU." : summary) +
                "\n\nClasses informadas pelo Windows. Valores iguais ou reservados não permitem ordenar núcleos. Não representam um ranking CPPC nem desempenho medido.",
                "Classes de CPU por grupo");
        }
        catch (Exception ex) { MessageBox.Show(this, ex.Message, "Classes de CPU indisponíveis"); }
    }

    private async void ShutdownHistory_Click(object sender, RoutedEventArgs e)
    {
        var button = (Button)sender;
        button.IsEnabled = false;
        try
        {
            var lines = await Task.Run(ReadShutdownEvents);
            if (!IsLoaded) return;
            MessageBox.Show(this, (lines.Count == 0 ? "Nenhum registro nos últimos sete dias." : string.Join("\n", lines)) +
                "\n\nOs horários indicam o registro pelo Windows, em geral no próximo boot. Os eventos 41 e 6008 podem indicar a mesma interrupção e não identificam a causa.",
                "Desligamentos inesperados · até 20 registros em sete dias");
        }
        catch (Exception ex) { if (IsLoaded) MessageBox.Show(this, ex.Message, "Registro de eventos indisponível"); }
        finally { button.IsEnabled = true; }
    }

    public static List<string> ReadShutdownEvents()
    {
        const string query = "*[System[((Provider[@Name='Microsoft-Windows-Kernel-Power'] and EventID=41) or " +
            "(Provider[@Name='EventLog'] and EventID=6008)) and TimeCreated[timediff(@SystemTime) <= 604800000]]]";
        using var reader = new EventLogReader(new EventLogQuery("System", PathType.LogName, query) { ReverseDirection = true });
        var lines = new List<string>();
        while (lines.Count < 20)
        {
            using var item = reader.ReadEvent();
            if (item == null) break;
            lines.Add($"{item.TimeCreated:dd/MM/yyyy HH:mm:ss} · {item.ProviderName} · {item.Id}");
        }
        return lines;
    }
}
