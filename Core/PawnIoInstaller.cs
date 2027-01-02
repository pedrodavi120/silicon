using System.Diagnostics;
using System.IO;

namespace Silicon;

public static class PawnIoInstaller
{
    public const string OfficialSite = "https://pawnio.eu/";

    public static ProcessStartInfo? CreateCommand(string localAppData)
    {
        if (!Path.IsPathFullyQualified(localAppData)) return null;
        string winget = Path.Combine(localAppData, @"Microsoft\WindowsApps\winget.exe");
        return new ProcessStartInfo(winget)
        {
            UseShellExecute = false,
            ArgumentList =
            {
                "install", "--id", "namazso.PawnIO", "--exact", "--source", "winget",
                "--accept-package-agreements", "--accept-source-agreements"
            }
        };
    }
}
