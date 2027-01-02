using System.IO;
using System.Net.Http;

namespace Silicon;

/// <summary>Somente GETs públicos do atualizador. Não encaminha cabeçalhos para o CDN.</summary>
public sealed class ReleaseRedirectHandler(HttpMessageHandler inner) : DelegatingHandler(inner)
{
    protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken token)
    {
        var response = await base.SendAsync(request, token);
        for (int redirects = 0; (int)response.StatusCode is 301 or 302 or 303 or 307 or 308; redirects++)
        {
            var location = response.Headers.Location;
            response.Dispose();
            if (redirects >= 4 || location is not { IsAbsoluteUri: true, Scheme: "https", IsDefaultPort: true }
                || location.UserInfo.Length != 0
                || location.IdnHost is not ("release-assets.githubusercontent.com" or "objects.githubusercontent.com"))
                throw new InvalidDataException("Redirecionamento de atualização inválido ou excessivo.");

            using var next = new HttpRequestMessage(HttpMethod.Get, location);
            response = await base.SendAsync(next, token);
        }
        return response;
    }
}
