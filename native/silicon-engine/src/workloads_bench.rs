use std::hint::black_box;
use std::time::Instant;

/// Resultado das cargas reais estilo Geekbench (compatível com C ABI).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkloadsResult {
    /// Throughput de SHA-256 puro (FIPS 180-4) em MB/s.
    pub sha256_mbs: f64,
    /// Throughput de compressão + descompressão LZ-style em MB/s.
    pub compression_mbs: f64,
    /// Desempenho de GEMM FP32 (2 * N^3 FLOPs) em GFLOP/s.
    pub gemm_gflops: f64,
    /// Taxa de parsing estruturado (registros/s).
    pub parse_records_per_s: f64,
}

// ------------------------------------------------------------------ SHA-256 (FIPS 180-4)

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, chunk) in block.chunks_exact(4).enumerate() {
        w[i] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K256[i])
            .wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);

        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut chunks = data.chunks_exact(64);
    for chunk in &mut chunks {
        let mut block = [0u8; 64];
        block.copy_from_slice(chunk);
        sha256_compress(&mut state, &block);
    }
    let rem = chunks.remainder();
    let mut tail = [0u8; 128];
    tail[..rem.len()].copy_from_slice(rem);
    tail[rem.len()] = 0x80;
    let bit_len = (data.len() as u64).wrapping_mul(8);
    if rem.len() < 56 {
        tail[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let mut block = [0u8; 64];
        block.copy_from_slice(&tail[..64]);
        sha256_compress(&mut state, &block);
    } else {
        tail[120..128].copy_from_slice(&bit_len.to_be_bytes());
        let mut b0 = [0u8; 64];
        let mut b1 = [0u8; 64];
        b0.copy_from_slice(&tail[..64]);
        b1.copy_from_slice(&tail[64..128]);
        sha256_compress(&mut state, &b0);
        sha256_compress(&mut state, &b1);
    }
    let mut out = [0u8; 32];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn bench_sha256_mbs(buffer_bytes: usize, reps: usize) -> f64 {
    let data: Vec<u8> = (0..buffer_bytes.max(1024))
        .map(|i| ((i.wrapping_mul(131).wrapping_add(17)) & 0xFF) as u8)
        .collect();
    let t0 = Instant::now();
    let mut digest_acc = 0u8;
    for _ in 0..reps.max(1) {
        let h = sha256(&data);
        digest_acc ^= h[0];
    }
    black_box(digest_acc);
    let secs = t0.elapsed().as_secs_f64();
    if secs > 0.0 {
        (data.len() as f64 * reps.max(1) as f64) / 1_048_576.0 / secs
    } else {
        0.0
    }
}

// ------------------------------------------------------------------ Compressão LZ-style (RLE + byte stream)

pub fn rle_compress(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() / 2);
    let mut i = 0;
    while i < input.len() {
        let b = input[i];
        let mut run = 1usize;
        while i + run < input.len() && input[i + run] == b && run < 255 {
            run += 1;
        }
        out.push(run as u8);
        out.push(b);
        i += run;
    }
    out
}

pub fn rle_decompress(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < input.len() {
        let count = input[i] as usize;
        let b = input[i + 1];
        out.resize(out.len() + count, b);
        i += 2;
    }
    out
}

pub fn bench_compression_mbs(buffer_bytes: usize, reps: usize) -> f64 {
    let mut data = Vec::with_capacity(buffer_bytes.max(1024));
    let mut v = 0u8;
    while data.len() < buffer_bytes.max(1024) {
        let run = ((v as usize % 11) + 1).min(buffer_bytes.max(1024) - data.len());
        data.resize(data.len() + run, v);
        v = v.wrapping_add(13);
    }
    let t0 = Instant::now();
    let mut acc = 0usize;
    for _ in 0..reps.max(1) {
        let c = rle_compress(&data);
        let d = rle_decompress(&c);
        acc = acc.wrapping_add(d.len());
    }
    black_box(acc);
    let secs = t0.elapsed().as_secs_f64();
    if secs > 0.0 {
        (data.len() as f64 * reps.max(1) as f64 * 2.0) / 1_048_576.0 / secs
    } else {
        0.0
    }
}

// ------------------------------------------------------------------ GEMM FP32 (tiled)

pub fn bench_gemm_gflops(n: usize, reps: usize) -> f64 {
    let dim = n.clamp(32, 512);
    let a: Vec<f32> = (0..dim * dim).map(|i| ((i % 97) as f32) * 0.01).collect();
    let b: Vec<f32> = (0..dim * dim).map(|i| ((i % 89) as f32) * 0.01).collect();
    let mut c = vec![0.0f32; dim * dim];
    const TILE: usize = 32;

    let t0 = Instant::now();
    for _ in 0..reps.max(1) {
        c.fill(0.0);
        for ii in (0..dim).step_by(TILE) {
            for kk in (0..dim).step_by(TILE) {
                for jj in (0..dim).step_by(TILE) {
                    let i_end = (ii + TILE).min(dim);
                    let k_end = (kk + TILE).min(dim);
                    let j_end = (jj + TILE).min(dim);
                    for i in ii..i_end {
                        for k in kk..k_end {
                            let aik = a[i * dim + k];
                            let row_c = &mut c[i * dim + jj..i * dim + j_end];
                            let row_b = &b[k * dim + jj..k * dim + j_end];
                            for (dst, &bv) in row_c.iter_mut().zip(row_b.iter()) {
                                *dst = aik.mul_add(bv, *dst);
                            }
                        }
                    }
                }
            }
        }
        black_box(c[0]);
    }
    let secs = t0.elapsed().as_secs_f64();
    let flops = 2.0 * (dim as f64).powi(3) * reps.max(1) as f64;
    if secs > 0.0 {
        flops / secs / 1e9
    } else {
        0.0
    }
}

// ------------------------------------------------------------------ Parsing estruturado (estilo JSON KV)

pub fn parse_kv_records(text: &str) -> (usize, i64) {
    let mut count = 0usize;
    let mut sum = 0i64;
    for line in text.lines() {
        let trimmed = line.trim().trim_matches(|c| c == '{' || c == '}' || c == ',');
        for pair in trimmed.split(',') {
            if let Some((_k, v)) = pair.split_once(':') {
                let val = v.trim().trim_matches('"');
                if let Ok(num) = val.parse::<i64>() {
                    sum = sum.wrapping_add(num);
                }
                count += 1;
            }
        }
    }
    (count, sum)
}

pub fn bench_parse_records_per_s(records: usize, reps: usize) -> f64 {
    let mut corpus = String::with_capacity(records.max(64) * 48);
    for i in 0..records.max(64) {
        corpus.push_str(&format!("{{\"id\":{i},\"core\":{},\"temp\":{}}}\n", i % 16, 40 + (i % 45)));
    }
    let t0 = Instant::now();
    let mut total_fields = 0usize;
    let mut checksum = 0i64;
    for _ in 0..reps.max(1) {
        let (cnt, sum) = parse_kv_records(&corpus);
        total_fields += cnt;
        checksum = checksum.wrapping_add(sum);
    }
    black_box(checksum);
    let secs = t0.elapsed().as_secs_f64();
    if secs > 0.0 {
        total_fields as f64 / secs
    } else {
        0.0
    }
}

/// Executa a suíte rápida de cargas reais estilo Geekbench (single-thread).
pub fn run_workloads() -> WorkloadsResult {
    WorkloadsResult {
        sha256_mbs: bench_sha256_mbs(256 << 10, 32),
        compression_mbs: bench_compression_mbs(256 << 10, 24),
        gemm_gflops: bench_gemm_gflops(256, 4),
        parse_records_per_s: bench_parse_records_per_s(2000, 20),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_fips_abc_vector() {
        let h = sha256(b"abc");
        let hex: String = h.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn rle_roundtrip_preserves_data() {
        let input = b"aaaabbbbccccdddddd123456".to_vec();
        let compressed = rle_compress(&input);
        let decompressed = rle_decompress(&compressed);
        assert_eq!(decompressed, input);
    }

    #[test]
    fn parse_kv_records_counts_and_sums_values() {
        let text = "{\"id\":10,\"temp\":55}\n{\"id\":20,\"temp\":60}\n";
        let (count, sum) = parse_kv_records(text);
        assert_eq!(count, 4);
        assert_eq!(sum, 145);
    }

    #[test]
    fn gemm_reports_positive_gflops() {
        let g = bench_gemm_gflops(64, 1);
        assert!(g.is_finite() && g > 0.0);
    }
}
