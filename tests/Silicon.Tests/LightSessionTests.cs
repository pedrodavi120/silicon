using Xunit;

namespace Silicon.Tests;

public class LightSessionTests
{
    private sealed class Backend : ILightBackend
    {
        public int Released, Ended;
        public string Name => "test";
        public int MinIntervalMs => 0;
        public int Acquire(LightDevice d, bool exclusive) => 0;
        public int Send(LightDevice d, ReadOnlySpan<(byte R, byte G, byte B)> colors) => 0;
        public bool Release(LightDevice d)
        {
            Released++;
            return d.Id switch { "throw" => throw new InvalidOperationException(), "fail" => false, _ => true };
        }
        public bool EndSession() { Ended++; return true; }
        public string ErrorText(int e) => "";
        public void Shutdown() { }
    }

    [Theory]
    [InlineData("ok", true)]
    [InlineData("throw", false)]
    [InlineData("fail", false)]
    public void TriesEveryDeviceAndClosesEachBackendOnce(string first, bool success)
    {
        var a = new Backend();
        var b = new Backend();
        Assert.Equal(success, LightSession.ReleaseAll(new[]
        {
            new LightDevice { Backend = a, Id = first },
            new LightDevice { Backend = b },
            new LightDevice { Backend = b }
        }));
        Assert.Equal((1, 1), (a.Released, a.Ended));
        Assert.Equal((2, 1), (b.Released, b.Ended));
    }
}
