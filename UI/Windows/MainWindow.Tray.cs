using System.Windows;
using Forms = System.Windows.Forms;

namespace Silicon;

public partial class MainWindow
{
    private TrayController? _trayController;

    private void Tray_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            _trayController ??= new TrayController(this);
            _trayController.Minimize();
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, $"Não foi possível minimizar para a bandeja.\n{ex.Message}", "silicon");
        }
    }
}

public sealed class TrayController(Window window) : IDisposable
{
    private Forms.NotifyIcon? _tray;
    private Forms.ContextMenuStrip? _trayMenu;
    private System.Drawing.Icon? _trayIcon;
    private WindowState _beforeTray;

    public void Minimize()
    {
        if (_tray != null) return;
        _beforeTray = window.WindowState;
        try
        {
            using var stream = Application.GetResourceStream(new Uri("/silicon;component/Assets/app.ico", UriKind.Relative)).Stream;
            _trayIcon = new System.Drawing.Icon(stream, 32, 32);
            _trayMenu = new Forms.ContextMenuStrip();
            _trayMenu.Items.Add("Restaurar silicon", null, (_, _) => window.Dispatcher.InvokeAsync(Restore));
            _trayMenu.Items.Add("Sair", null, (_, _) => window.Dispatcher.InvokeAsync(window.Close));
            _tray = new Forms.NotifyIcon
            {
                Icon = _trayIcon,
                Text = "silicon · Clique para restaurar",
                ContextMenuStrip = _trayMenu
            };
            _tray.MouseClick += (_, args) =>
            {
                if (args.Button == Forms.MouseButtons.Left) window.Dispatcher.InvokeAsync(Restore);
            };
            _tray.Visible = true;
            // Manter a janela minimizada permite que uma segunda instância use SW_RESTORE.
            window.WindowState = WindowState.Minimized;
            window.StateChanged += OnStateChanged;
            window.ShowInTaskbar = false;
        }
        catch
        {
            Dispose();
            window.ShowInTaskbar = true;
            window.WindowState = _beforeTray;
            throw;
        }
    }

    public void Restore()
    {
        if (_tray == null) return;
        window.WindowState = _beforeTray;
        window.Activate();
    }

    private void OnStateChanged(object? sender, EventArgs args)
    {
        if (window.WindowState == WindowState.Minimized) return;
        Dispose();
        window.ShowInTaskbar = true;
    }

    public void Dispose()
    {
        window.StateChanged -= OnStateChanged;
        _tray?.Dispose();
        _tray = null;
        _trayMenu?.Dispose();
        _trayMenu = null;
        _trayIcon?.Dispose();
        _trayIcon = null;
    }
}
