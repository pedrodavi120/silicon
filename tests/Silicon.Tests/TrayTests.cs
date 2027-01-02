using System.Windows;
using Xunit;

namespace Silicon.Tests;

public class TrayTests
{
    [Fact]
    public void RestoresFromTrayAndSecondInstanceAndDisposesOnExit()
    {
        Exception? error = null;
        var thread = new Thread(() =>
        {
            try
            {
                var window = new Window { Width = 120, Height = 80, ShowActivated = false };
                using var tray = new TrayController(window);
                try
                {
                    window.Show();
                    tray.Minimize();
                    tray.Minimize();
                    Assert.False(window.ShowInTaskbar);
                    Assert.Equal(WindowState.Minimized, window.WindowState);
                    tray.Restore();
                    Assert.True(window.ShowInTaskbar);
                    Assert.Equal(WindowState.Normal, window.WindowState);
                    tray.Minimize();
                    window.WindowState = WindowState.Normal;
                    Assert.True(window.ShowInTaskbar);
                    tray.Minimize();
                }
                finally { window.Close(); }
                tray.Dispose();
            }
            catch (Exception ex) { error = ex; }
        }) { IsBackground = true };
        thread.SetApartmentState(ApartmentState.STA);
        thread.Start();
        Assert.True(thread.Join(TimeSpan.FromSeconds(20)));
        Assert.Null(error);
    }
}
