using System.IO;
using System.Text.Json;
using Xunit;

namespace Silicon.Tests;

public sealed class LightProfileTests : IDisposable
{
    private readonly DirectoryInfo _folder = Directory.CreateTempSubdirectory();
    private readonly LightProfile _profile = new("rainbow", 1, 2, 3, 42.5, 9);

    public void Dispose() => _folder.Delete(true);

    [Fact]
    public void RoundTripPreservesIndependentSlotsWithoutConnectedDevices()
    {
        Assert.Null(LightProfile.Load(_folder.FullName, 1));
        _profile.Save(_folder.FullName, 1);
        _profile.Save(_folder.FullName, 5);
        var edited = _profile with { Effect = "cpu", Speed = 1 };
        edited.Save(_folder.FullName, 1);
        Assert.Equal(edited, LightProfile.Load(_folder.FullName, 1));
        Assert.Equal(_profile, LightProfile.Load(_folder.FullName, 5));
        Assert.Equal(2, _folder.GetFiles().Length);
    }

    [Theory]
    [InlineData("invalid", 50, 1)]
    [InlineData("static", -1, 1)]
    [InlineData("load", 101, 1)]
    [InlineData("gpu", 50, 11)]
    [InlineData("off", 50, 0)]
    public void InvalidProfileDoesNotOverwriteSavedEffect(string effect, double brightness, int speed)
    {
        _profile.Save(_folder.FullName, 2);
        var invalid = _profile with { Effect = effect, Brightness = brightness, Speed = speed };
        Assert.Throws<InvalidDataException>(() => invalid.Save(_folder.FullName, 2));
        Assert.Equal(_profile, LightProfile.Load(_folder.FullName, 2));
    }

    [Fact]
    public void RejectsIncompleteOrCorruptFiles()
    {
        _profile.Save(_folder.FullName, 1);
        var path = Assert.Single(_folder.GetFiles()).FullName;
        File.WriteAllText(path, """{"Effect":"off","Speed":5}""");
        Assert.Throws<JsonException>(() => LightProfile.Load(_folder.FullName, 1));
        File.WriteAllText(path, "{");
        Assert.Throws<JsonException>(() => LightProfile.Load(_folder.FullName, 1));
        Assert.Throws<ArgumentOutOfRangeException>(() => LightProfile.Load(_folder.FullName, 6));
    }
}
