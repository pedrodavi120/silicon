using System.IO;
using System.Net;
using System.Net.Http;
using Xunit;

namespace Silicon.Tests;

public class ReleaseRedirectTests
{
    private const string Api = "https://api.github.com/repos/pedrodavi120/silicon/releases/assets/1";
    private const string Cdn = "https://release-assets.githubusercontent.com/file";

    private sealed class Stub(params string[] redirects) : HttpMessageHandler
    {
        public int Calls { get; private set; }
        protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken token)
        {
            int index = Calls++;
            if (index > 0)
            {
                Assert.Equal(Cdn, request.RequestUri!.AbsoluteUri);
                Assert.Empty(request.Headers);
            }
            var response = new HttpResponseMessage(HttpStatusCode.OK);
            if (index < redirects.Length)
            {
                response.StatusCode = HttpStatusCode.Redirect;
                response.Headers.Location = new Uri(redirects[index]);
            }
            return Task.FromResult(response);
        }
    }

    [Fact]
    public async Task AcceptsGithubCdnWithoutForwardingHeaders()
    {
        var stub = new Stub(Cdn);
        using var http = new HttpClient(new ReleaseRedirectHandler(stub));
        http.DefaultRequestHeaders.Accept.ParseAdd("application/octet-stream");
        using var result = await http.GetAsync(Api);
        Assert.Equal(HttpStatusCode.OK, result.StatusCode);
        Assert.Equal(2, stub.Calls);
    }

    [Theory]
    [InlineData("http://release-assets.githubusercontent.com/file")]
    [InlineData("https://release-assets.githubusercontent.com.example.org/file")]
    [InlineData("https://release-assets.githubusercontent.com:444/file")]
    [InlineData("https://name@release-assets.githubusercontent.com/file")]
    public async Task ValidatesEveryHopBeforeSending(string invalid)
    {
        var stub = new Stub(Cdn, invalid);
        using var http = new HttpClient(new ReleaseRedirectHandler(stub));
        await Assert.ThrowsAsync<InvalidDataException>(() => http.GetAsync(Api));
        Assert.Equal(2, stub.Calls);
    }

    [Fact]
    public async Task StopsRedirectLoops()
    {
        var stub = new Stub(Cdn, Cdn, Cdn, Cdn, Cdn);
        using var http = new HttpClient(new ReleaseRedirectHandler(stub));
        await Assert.ThrowsAsync<InvalidDataException>(() => http.GetAsync(Api));
        Assert.Equal(5, stub.Calls);
    }
}
