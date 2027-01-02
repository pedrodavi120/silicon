using System.IO;
using Xunit;

namespace Silicon.Tests;

public class ReleaseUpdateTests
{
    private const string Hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    private const string Entry = Hash + "  silicon.zip\r\n";

    [Fact]
    public void RequiresMatchingGithubDigest()
    {
        Assert.Equal(Hash, ReleaseUpdate.VerifyMetadata("1.2.3", Entry, "sha256:" + Hash).Hash);
        Assert.Throws<InvalidDataException>(() => ReleaseUpdate.VerifyMetadata("1.2.3", Entry, null));
        Assert.Throws<InvalidDataException>(() => ReleaseUpdate.VerifyMetadata("1.2.3", Entry, "sha256:" + new string('a', 64)));
    }

    [Theory]
    [InlineData("latest", Entry)]
    [InlineData("1.2", Entry)]
    [InlineData("1.2.3", Entry + Entry)]
    [InlineData("1.2.3", Hash + "  other-silicon.zip")]
    [InlineData("1.2.3", "invalid  silicon.zip")]
    public void RejectsInvalidMetadata(string version, string manifest) =>
        Assert.Throws<InvalidDataException>(() => ReleaseUpdate.Parse(version, manifest));

    [Fact]
    public async Task PublishesOnlyMatchingBytesAndNeverOverwrites()
    {
        var update = ReleaseUpdate.Parse("0.20.0\r\n", Hash + "  silicon.exe\n" + Entry);
        Assert.True(update.Version > new Version(0, 19, 0, 0));
        var dir = Directory.CreateTempSubdirectory();
        var path = Path.Combine(dir.FullName, "silicon.zip");
        try
        {
            Task Save(string data) => update.SaveVerifiedAsync(new MemoryStream(System.Text.Encoding.ASCII.GetBytes(data)), path, default);
            await Assert.ThrowsAsync<InvalidDataException>(() => Save("bad"));
            Assert.Empty(dir.GetFiles());
            await Save("abc");
            Assert.Equal("abc", File.ReadAllText(path));
            File.WriteAllText(path, "original");
            await Assert.ThrowsAsync<IOException>(() => Save("abc"));
            Assert.Equal("original", File.ReadAllText(path));
            Assert.Single(dir.GetFiles());
        }
        finally { dir.Delete(true); }
    }
}
