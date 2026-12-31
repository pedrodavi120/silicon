using System.Runtime.InteropServices;

namespace ResetExplode;

/// <summary>
/// Ponte P/Invoke para o motor nativo em Rust (<c>silicon_engine.dll</c>).
/// Falha de forma segura: se a DLL não estiver presente ou compatível, <see cref="IsAvailable"/>
/// retorna <c>false</c> e os chamadores usam a implementação gerenciada em C#.
/// </summary>
public static class RustEngine
{
    private const string DllName = "silicon_engine";

    private static readonly Lazy<string?> _version = new(ProbeVersion);

    public static bool IsAvailable => _version.Value is not null;
    public static string? Version => _version.Value;

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr silicon_engine_version();

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern double silicon_memory_latency_ns(ulong bytes, ulong steps, IntPtr cancel);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern int silicon_memory_bandwidth(
        ulong bytes, uint reps, IntPtr cancel, out double outReadGbs, out double outCopyGbs);

    private static string? ProbeVersion()
    {
        try
        {
            IntPtr ptr = silicon_engine_version();
            return ptr == IntPtr.Zero ? null : Marshal.PtrToStringAnsi(ptr);
        }
        catch (DllNotFoundException) { return null; }
        catch (BadImageFormatException) { return null; }
        catch (EntryPointNotFoundException) { return null; }
    }

    public static unsafe bool TryMeasureLatencyNs(long bytes, long steps, CancellationToken ct, out double ns)
    {
        ns = 0;
        if (!IsAvailable) return false;

        IntPtr cancelPtr = (IntPtr)NativeMemory.AllocZeroed(1);
        try
        {
            using var reg = ct.Register(static ptr =>
                Volatile.Write(ref *(byte*)(IntPtr)ptr!, 1), cancelPtr);
            double result = silicon_memory_latency_ns((ulong)bytes, (ulong)steps, cancelPtr);
            if (!double.IsFinite(result) || result <= 0) return false;
            ns = result;
            return true;
        }
        finally
        {
            NativeMemory.Free((void*)cancelPtr);
        }
    }

    public static unsafe bool TryMeasureBandwidth(long bytes, int reps, CancellationToken ct, out double readGbs, out double copyGbs)
    {
        readGbs = 0;
        copyGbs = 0;
        if (!IsAvailable) return false;

        IntPtr cancelPtr = (IntPtr)NativeMemory.AllocZeroed(1);
        try
        {
            using var reg = ct.Register(static ptr =>
                Volatile.Write(ref *(byte*)(IntPtr)ptr!, 1), cancelPtr);
            int rc = silicon_memory_bandwidth((ulong)bytes, (uint)Math.Max(1, reps), cancelPtr, out double read, out double copy);
            if (rc != 0 || !double.IsFinite(read) || !double.IsFinite(copy)) return false;
            readGbs = read;
            copyGbs = copy;
            return true;
        }
        finally
        {
            NativeMemory.Free((void*)cancelPtr);
        }
    }
}
