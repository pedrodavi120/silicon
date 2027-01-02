using System.Text.Json.Serialization;
using System.IO;
using System.Text.Json;

namespace Silicon;

/// <summary>Somente o efeito visual. Dispositivos e exclusividade continuam sob controle do usuário.</summary>
public sealed record LightProfile(string Effect, [property: JsonRequired] byte R, [property: JsonRequired] byte G,
    [property: JsonRequired] byte B, [property: JsonRequired] double Brightness, int Speed)
{
    private void Validate()
    {
        if (Effect is not ("static" or "breath" or "rainbow" or "cpu" or "gpu" or "load" or "off")
            || !double.IsFinite(Brightness) || Brightness is < 0 or > 100 || Speed is < 1 or > 10)
            throw new InvalidDataException("Perfil de iluminação inválido.");
    }

    private static string ProfilePath(string folder, int slot)
    {
        if (slot is < 1 or > 5) throw new ArgumentOutOfRangeException(nameof(slot));
        return Path.Combine(folder, $"rgb-{slot}.json");
    }

    public static LightProfile? Load(string folder, int slot)
    {
        var path = ProfilePath(folder, slot);
        if (!File.Exists(path)) return null;
        using var stream = File.OpenRead(path);
        if (stream.Length > 4096) throw new InvalidDataException("Perfil de iluminação muito grande.");
        var profile = JsonSerializer.Deserialize<LightProfile>(stream)
            ?? throw new InvalidDataException("Perfil vazio.");
        profile.Validate();
        return profile;
    }

    public void Save(string folder, int slot)
    {
        Validate();
        var path = ProfilePath(folder, slot);
        Directory.CreateDirectory(folder);
        var temp = path + "." + Guid.NewGuid().ToString("N");
        try
        {
            File.WriteAllText(temp, JsonSerializer.Serialize(this));
            File.Move(temp, path, true);
        }
        finally { File.Delete(temp); }
    }
}
