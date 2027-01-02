using System.Windows;
using Forms = System.Windows.Forms;

namespace Silicon;

public partial class MainWindow
{
    private Forms.NotifyIcon? _tray;
    private Forms.ContextMenuStrip? _trayMenu;
    private System.Drawing.Icon? _trayIcon;
    private WindowState _beforeTray;

    private void Tray_Click(object sender, RoutedEventArgs e)
    {
        if (_tray != null) return;
        _beforeTray = WindowState;
        try
        {
            using var stream = Application.GetResourceStream(new Uri("/Assets/app.ico", UriKind.Relative)).Stream;
            _trayIcon = new System.Drawing.Icon(stream, 32, 32);
            _trayMenu = new Forms.ContextMenuStrip();
            _trayMenu.Items.Add("Restaurar silicon", null, (_, _) => Dispatcher.InvokeAsync(RestoreTray));
            _trayMenu.Items.Add("Sair", null, (_, _) => Dispatcher.InvokeAsync(Close));
            _tray = new Forms.NotifyIcon
            {
                Icon = _trayIcon,
                Text = "silicon · Clique para restaurar",
                ContextMenuStrip = _trayMenu
            };
            _tray.MouseClick += (_, args) =>
            {
                if (args.Button == Forms.MouseButtons.Left) Dispatcher.InvokeAsync(RestoreTray);
            };
            _tray.Visible = true;
            // Manter a janela minimizada permite que uma segunda instância use SW_RESTORE.
            WindowState = WindowState.Minimized;
            ShowInTaskbar = false;
        }
        catch (Exception ex)
        {
            LeaveTray();
            WindowState = _beforeTray;
            MessageBox.Show(this, $"Não foi possível minimizar para a bandeja.\n{ex.Message}", "silicon");
        }
    }

    private void RestoreTray()
    {
        if (_tray == null) return;
        WindowState = _beforeTray;
        Activate();
    }

    private void LeaveTray()
    {
        if (_tray == null && _trayMenu == null && _trayIcon == null) return;
        DisposeTray();
        ShowInTaskbar = true;
    }

    private void DisposeTray()
    {
        _tray?.Dispose();
        _tray = null;
        _trayMenu?.Dispose();
        _trayMenu = null;
        _trayIcon?.Dispose();
        _trayIcon = null;
    }
}
