using Xunit;

namespace Silicon.Tests;

public sealed class PawnIoInstallerTests
{
    [Theory]
    [InlineData("")]
    [InlineData(@"Users\Local")]
    [InlineData(@"C:Local")]
    public void RejectsRelativePaths(string root)
        => Assert.Null(PawnIoInstaller.CreateCommand(root));

    [Fact]
    public void UsesAbsoluteAliasAndExactPackageWithoutShell()
    {
        const string root = @"C:\Users\Ana & Pedro\AppData\Local";
        var command = PawnIoInstaller.CreateCommand(root);
        Assert.NotNull(command);
        Assert.Equal(root + @"\Microsoft\WindowsApps\winget.exe", command.FileName);
        Assert.False(command.UseShellExecute);
        Assert.Equal(new[] { "install", "--id", "namazso.PawnIO", "--exact", "--source", "winget",
            "--accept-package-agreements", "--accept-source-agreements" }, command.ArgumentList);
    }
}
