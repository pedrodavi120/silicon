using System.IO;
using System.Text.Json;
using System.Net.Http;
using System.Security.Cryptography;

namespace Silicon;

public sealed record ReleaseUpdate(Version Version, string Hash)
{
    private const string Releases = "https://api.github.com/repos/pedrodavi120/silicon/releases/";
    private long ZipId { get; init; }
    private static readonly HttpClient Http = new(new ReleaseRedirectHandler(
        new HttpClientHandler { AllowAutoRedirect = false, UseCookies = false }))
    {
        BaseAddress = new Uri(Releases),
        MaxResponseContentBufferSize = 65536,
        DefaultRequestHeaders = { { "User-Agent", "silicon/0.20" } }
    };

    private static async Task<HttpResponseMessage> GetAssetAsync(long id, CancellationToken token)
    {
        if (id <= 0) throw new InvalidDataException("Identificador de arquivo inválido.");
        using var request = new HttpRequestMessage(HttpMethod.Get, $"assets/{id}");
        request.Headers.Accept.ParseAdd("application/octet-stream");
        return await Http.SendAsync(request, HttpCompletionOption.ResponseHeadersRead, token);
    }

    private static async Task<string> ReadMetadataAsync(long id, CancellationToken token)
    {
        using var response = await GetAssetAsync(id, token);
        response.EnsureSuccessStatusCode();
        await response.Content.LoadIntoBufferAsync(65536).WaitAsync(token);
        return await response.Content.ReadAsStringAsync(token);
    }

    public static async Task<ReleaseUpdate> CheckAsync(CancellationToken token)
    {
        using var response = await Http.GetAsync("latest", token);
        if (response.StatusCode == System.Net.HttpStatusCode.NotFound)
            throw new InvalidDataException("Não há uma publicação disponível no GitHub.");
        response.EnsureSuccessStatusCode();
        using var json = JsonDocument.Parse(await response.Content.ReadAsStringAsync(token));
        var root = json.RootElement;
        var tag = root.GetProperty("tag_name").GetString() ?? "";
        var assets = root.GetProperty("assets").EnumerateArray()
            .ToDictionary(a => a.GetProperty("name").GetString()!, StringComparer.Ordinal);
        long AssetId(string name) => assets.TryGetValue(name, out var asset)
            ? asset.GetProperty("id").GetInt64()
            : throw new InvalidDataException($"Arquivo ausente na publicação: {name}.");
        long zipId = AssetId("silicon.zip");
        if (!assets["silicon.zip"].TryGetProperty("digest", out var digest))
            throw new InvalidDataException("SHA-256 indisponível na publicação.");
        var version = tag == "latest" ? await ReadMetadataAsync(AssetId("VERSION.txt"), token) : tag.TrimStart('v');
        var manifest = await ReadMetadataAsync(AssetId("SHA256SUMS.txt"), token);
        return VerifyMetadata(version, manifest, digest.GetString()) with { ZipId = zipId };
    }

    public static ReleaseUpdate VerifyMetadata(string version, string manifest, string? digest)
    {
        var update = Parse(version, manifest);
        if (!string.Equals("sha256:" + update.Hash, digest, StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("O SHA-256 do GitHub diverge do manifesto. Verificação interrompida.");
        return update;
    }

    public static ReleaseUpdate Parse(string version, string manifest)
    {
        if (!System.Version.TryParse(version.Trim(), out var parsed) || parsed.Build < 0 || parsed.Revision >= 0)
            throw new InvalidDataException("Versão inválida na publicação.");

        var entries = manifest.Split('\n')
            .Select(line => line.Split(' ', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries))
            .Where(parts => parts.Length == 2 && parts[1] == "silicon.zip").ToArray();
        if (entries.Length != 1 || entries[0][0].Length != 64 || !entries[0][0].All(Uri.IsHexDigit))
            throw new InvalidDataException("SHA-256 do silicon.zip ausente, inválido ou duplicado.");
        return new(parsed, entries[0][0]);
    }

    public async Task DownloadAsync(string destination, CancellationToken token)
    {
        using var response = await GetAssetAsync(ZipId, token);
        response.EnsureSuccessStatusCode();
        await using var source = await response.Content.ReadAsStreamAsync(token);
        await SaveVerifiedAsync(source, destination, token);
    }

    public async Task SaveVerifiedAsync(Stream source, string destination, CancellationToken token)
    {
        string temp = destination + "." + Guid.NewGuid().ToString("N") + ".part";
        var file = new FileStream(temp, FileMode.CreateNew, FileAccess.Write, FileShare.None, 81920, true);
        try
        {
            await using (file)
            {
                using var sha = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
                var buffer = new byte[81920];
                long total = 0;
                int count;
                while ((count = await source.ReadAsync(buffer, token)) > 0)
                {
                    total += count;
                    if (total > 512L * 1024 * 1024) throw new InvalidDataException("Pacote acima de 512 MiB.");
                    sha.AppendData(buffer, 0, count);
                    await file.WriteAsync(buffer.AsMemory(0, count), token);
                }
                if (total == 0 || !Hash.Equals(Convert.ToHexString(sha.GetHashAndReset()), StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException("O SHA-256 do pacote diverge da publicação. Download descartado.");
            }
            File.Move(temp, destination);
        }
        catch
        {
            File.Delete(temp);
            throw;
        }
    }
}
