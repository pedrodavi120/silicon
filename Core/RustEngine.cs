using System.Runtime.InteropServices;

namespace Silicon;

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

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr silicon_gamesim_create();

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void silicon_gamesim_destroy(IntPtr state);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void silicon_gamesim_reset(IntPtr state);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern unsafe int silicon_gamesim_step(
        IntPtr state, uint threads, out double outMainMs, out double outParMs,
        float* outX, float* outY, byte* outTeam);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern unsafe int silicon_bench_render_pass(
        int* pixels, uint threads, uint spp, int* active, uint activeLen,
        long* samplesDone, int* bucketsDone, IntPtr cancel);

    [StructLayout(LayoutKind.Sequential)]
    public struct CacheSweepPoint
    {
        public ulong Bytes;
        public double LatencyNs;
        public double ReadGBs;
        public double WriteGBs;
        public double CopyGBs;
    }

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void silicon_stress_cpu(ulong seed, IntPtr cancel);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern unsafe ulong silicon_stress_ram_pass(ulong* buf, nuint len, ulong pattern);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern unsafe uint silicon_cache_sweep_default(
        CacheSweepPoint* outPoints, uint maxPoints, IntPtr cancel);

    [StructLayout(LayoutKind.Sequential)]
    public struct RamVerifyReport
    {
        public ulong TotalErrors;
        public ulong FirstErrorIndex;
        public ulong Expected;
        public ulong Actual;
        public uint PatternId;
    }

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern double silicon_inter_core_latency_ns(ulong iterations, IntPtr cancel);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void silicon_stress_cpu_core_cycle(uint logicalCores, ulong dwellMs, IntPtr cancel);

    [StructLayout(LayoutKind.Sequential)]
    public struct WorkloadsResult
    {
        public double Sha256MBs;
        public double CompressionMBs;
        public double GemmGflops;
        public double ParseRecordsPerSec;
    }

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern unsafe int silicon_stress_ram_multi_pattern(
        ulong* buf, nuint len, out RamVerifyReport outReport);

    [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
    private static extern int silicon_run_workloads(out WorkloadsResult outResult);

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

    public static IntPtr CreateGameSim()
    {
        if (!IsAvailable) return IntPtr.Zero;
        try { return silicon_gamesim_create(); }
        catch (EntryPointNotFoundException) { return IntPtr.Zero; }
    }

    public static void DestroyGameSim(IntPtr state)
    {
        if (state != IntPtr.Zero) silicon_gamesim_destroy(state);
    }

    public static void ResetGameSim(IntPtr state)
    {
        if (state != IntPtr.Zero) silicon_gamesim_reset(state);
    }

    public static unsafe bool StepGameSim(
        IntPtr state, int threads, out double mainMs, out double parMs,
        float[] outX, float[] outY, byte[] outTeam)
    {
        mainMs = 0;
        parMs = 0;
        if (state == IntPtr.Zero) return false;

        fixed (float* px = outX)
        fixed (float* py = outY)
        fixed (byte* pt = outTeam)
        {
            return silicon_gamesim_step(state, (uint)Math.Max(1, threads), out mainMs, out parMs, px, py, pt) == 0;
        }
    }

    public static unsafe bool TryRenderBenchPass(
        int[] pixels, int threads, int spp, int[] active,
        ref long samplesDone, ref int bucketsDone, CancellationToken ct, out bool completed)
    {
        completed = false;
        if (!IsAvailable) return false;

        IntPtr cancelPtr = (IntPtr)NativeMemory.AllocZeroed(1);
        try
        {
            using var reg = ct.Register(static ptr =>
                Volatile.Write(ref *(byte*)(IntPtr)ptr!, 1), cancelPtr);
            fixed (int* pPixels = pixels)
            fixed (int* pActive = active)
            fixed (long* pSamples = &samplesDone)
            fixed (int* pBuckets = &bucketsDone)
            {
                int rc = silicon_bench_render_pass(
                    pPixels, (uint)Math.Max(1, threads), (uint)Math.Max(1, spp),
                    pActive, (uint)active.Length, pSamples, pBuckets, cancelPtr);
                completed = rc == 1;
                return true;
            }
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
        finally
        {
            NativeMemory.Free((void*)cancelPtr);
        }
    }

    public static unsafe bool TryRunCpuStress(ulong seed, CancellationToken ct)
    {
        if (!IsAvailable) return false;

        IntPtr cancelPtr = (IntPtr)NativeMemory.AllocZeroed(1);
        try
        {
            using var reg = ct.Register(static ptr =>
                Volatile.Write(ref *(byte*)(IntPtr)ptr!, 1), cancelPtr);
            silicon_stress_cpu(seed, cancelPtr);
            return true;
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
        finally
        {
            NativeMemory.Free((void*)cancelPtr);
        }
    }

    public static unsafe bool TryRunRamStressPass(long[] chunk, ulong pattern, out long errors)
    {
        errors = 0;
        if (!IsAvailable || chunk.Length == 0) return false;

        try
        {
            fixed (long* ptr = chunk)
            {
                errors = (long)silicon_stress_ram_pass((ulong*)ptr, (nuint)chunk.Length, pattern);
                return true;
            }
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
    }

    public static unsafe bool TryMeasureCacheSweep(CancellationToken ct, out CacheSweepPoint[] points)
    {
        points = Array.Empty<CacheSweepPoint>();
        if (!IsAvailable) return false;

        var buffer = new CacheSweepPoint[10];
        IntPtr cancelPtr = (IntPtr)NativeMemory.AllocZeroed(1);
        try
        {
            using var reg = ct.Register(static ptr =>
                Volatile.Write(ref *(byte*)(IntPtr)ptr!, 1), cancelPtr);
            fixed (CacheSweepPoint* pOut = buffer)
            {
                uint count = silicon_cache_sweep_default(pOut, (uint)buffer.Length, cancelPtr);
                if (count == 0) return false;
                points = buffer[..(int)count];
                return true;
            }
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
        finally
        {
            NativeMemory.Free((void*)cancelPtr);
        }
    }

    public static unsafe bool TryMeasureInterCoreLatencyNs(long iterations, CancellationToken ct, out double ns)
    {
        ns = 0;
        if (!IsAvailable) return false;

        IntPtr cancelPtr = (IntPtr)NativeMemory.AllocZeroed(1);
        try
        {
            using var reg = ct.Register(static ptr =>
                Volatile.Write(ref *(byte*)(IntPtr)ptr!, 1), cancelPtr);
            double result = silicon_inter_core_latency_ns((ulong)Math.Max(1_000, iterations), cancelPtr);
            if (!double.IsFinite(result) || result <= 0) return false;
            ns = result;
            return true;
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
        finally
        {
            NativeMemory.Free((void*)cancelPtr);
        }
    }

    public static unsafe bool TryRunCpuCoreCycleStress(int logicalCores, long dwellMs, CancellationToken ct)
    {
        if (!IsAvailable) return false;

        IntPtr cancelPtr = (IntPtr)NativeMemory.AllocZeroed(1);
        try
        {
            using var reg = ct.Register(static ptr =>
                Volatile.Write(ref *(byte*)(IntPtr)ptr!, 1), cancelPtr);
            silicon_stress_cpu_core_cycle((uint)Math.Max(1, logicalCores), (ulong)Math.Max(10, dwellMs), cancelPtr);
            return true;
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
        finally
        {
            NativeMemory.Free((void*)cancelPtr);
        }
    }

    public static unsafe bool TryRunRamMultiPatternPass(long[] chunk, out RamVerifyReport report)
    {
        report = default;
        if (!IsAvailable || chunk.Length == 0) return false;

        try
        {
            fixed (long* ptr = chunk)
            {
                return silicon_stress_ram_multi_pattern((ulong*)ptr, (nuint)chunk.Length, out report) == 0;
            }
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
    }

    public static bool TryRunWorkloads(out WorkloadsResult result)
    {
        result = default;
        if (!IsAvailable) return false;
        try
        {
            return silicon_run_workloads(out result) == 0;
        }
        catch (EntryPointNotFoundException)
        {
            return false;
        }
    }
}
