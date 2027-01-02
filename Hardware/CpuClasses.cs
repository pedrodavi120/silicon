using System.Buffers.Binary;
using System.ComponentModel;
using System.IO;
using System.Runtime.InteropServices;

namespace Silicon;

public readonly record struct CpuClass(ushort Group, byte Core, byte Logical, byte Efficiency, byte Scheduling)
{
    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool GetSystemCpuSetInformation([Out] byte[]? buffer, uint length,
        out uint required, IntPtr process, uint flags);

    public static List<CpuClass> Read()
    {
        GetSystemCpuSetInformation(null, 0, out uint size, IntPtr.Zero, 0);
        if (size == 0) throw new Win32Exception(Marshal.GetLastWin32Error());
        var buffer = new byte[size];
        if (!GetSystemCpuSetInformation(buffer, size, out uint used, IntPtr.Zero, 0))
            throw new Win32Exception(Marshal.GetLastWin32Error());
        return Parse(buffer.AsSpan(0, checked((int)used)));
    }

    public static List<CpuClass> Parse(ReadOnlySpan<byte> buffer)
    {
        var result = new List<CpuClass>();
        while (!buffer.IsEmpty)
        {
            if (buffer.Length < 8) throw new InvalidDataException();
            int size = BinaryPrimitives.ReadInt32LittleEndian(buffer);
            if (size < 8 || size > buffer.Length) throw new InvalidDataException();
            if (BinaryPrimitives.ReadInt32LittleEndian(buffer[4..]) == 0)
            {
                if (size < 32) throw new InvalidDataException();
                result.Add(new(BinaryPrimitives.ReadUInt16LittleEndian(buffer[12..]),
                    buffer[15], buffer[14], buffer[18], buffer[20]));
            }
            buffer = buffer[size..];
        }
        return result;
    }

    public static string Describe(IEnumerable<CpuClass> cpus)
    {
        var groups = cpus.GroupBy(c => (c.Group, c.Scheduling, c.Efficiency))
            .OrderBy(g => g.Key.Group).ThenByDescending(g => g.Key.Scheduling).ThenByDescending(g => g.Key.Efficiency);
        return string.Join("\n", groups.Select(g =>
            $"Grupo {g.Key.Group} · agendamento {g.Key.Scheduling} · eficiência {g.Key.Efficiency} · núcleos {string.Join(", ", g.Select(c => c.Core).Distinct().Order())}"));
    }
}
