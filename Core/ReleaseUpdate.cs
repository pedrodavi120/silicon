using System.IO;
using System.Text.Json;
using System.Net.Http;
using System.Security.Cryptography;

namespace Silicon;

public sealed record ReleaseUpdate(Version Version, string Hash)
{
    private static readonly HttpClient Http = new()
    {
        BaseAddress = new Uri("https://github.com/pedrodavi120/silicon/releases/latest/download/"),
        MaxResponseContentBufferSize = 65536
    };

    public static async Task<ReleaseUpdate> CheckAsync(CancellationToken token)
    {
        using var request = new HttpRequestMessage(HttpMethod.Get,
            "https://api.github.com/repos/pedrodavi120/silicon/releases/latest");
        request.Headers.UserAgent.ParseAdd("silicon/0.20");
        using var response = await Http.SendAsync(request, token);
        if (response.StatusCode == System.Net.HttpStatusCode.NotFound)
            throw new InvalidDataException("Não há uma publicação disponível no GitHub.");
        response.EnsureSuccessStatusCode();
        using var json = JsonDocument.Parse(await response.Content.ReadAsStringAsync(token));
        var root = json.RootElement;
        var tag = root.GetProperty("tag_name").GetString() ?? "";
        var zip = root.GetProperty("assets").EnumerateArray()
            .SingleOrDefault(a => a.GetProperty("name").GetString() == "silicon.zip");
        if (zip.ValueKind != JsonValueKind.Object || !zip.TryGetProperty("digest", out var digest))
            throw new InvalidDataException("Pacote ou SHA-256 indisponível na publicação.");
        var version = tag == "latest" ? await Http.GetStringAsync("VERSION.txt", token) : tag.TrimStart('v');
        var manifest = await Http.GetStringAsync("SHA256SUMS.txt", token);
        return VerifyMetadata(version, manifest, digest.GetString());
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
        await using var source = await Http.GetStreamAsync("silicon.zip", token);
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
