using System.IO;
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
        var version = await Http.GetStringAsync("VERSION.txt", token);
        var manifest = await Http.GetStringAsync("SHA256SUMS.txt", token);
        return Parse(version, manifest);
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
