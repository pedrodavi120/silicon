/// Resumo estatístico determinístico para múltiplos resultados de benchmark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatsSummary {
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub median: f64,
    pub cv_percent: f64,
    pub stable: bool,
}

/// Calcula mínimo, máximo, média, mediana e coeficiente de variação (CV%).
/// Um benchmark é considerado estável quando `cv_percent < 3.0` e há ao menos 2 amostras válidas.
pub fn summarize(samples: &[f64]) -> Option<StatsSummary> {
    let mut vals: Vec<f64> = samples
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .collect();
    if vals.is_empty() {
        return None;
    }

    vals.sort_by(f64::total_cmp);
    let count = vals.len();
    let min = vals[0];
    let max = vals[count - 1];
    let mean = vals.iter().sum::<f64>() / count as f64;
    let median = if count % 2 == 1 {
        vals[count / 2]
    } else {
        (vals[count / 2 - 1] + vals[count / 2]) * 0.5
    };

    let cv_percent = if count >= 2 && mean > 0.0 {
        let var = vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (count - 1) as f64;
        (var.sqrt() / mean) * 100.0
    } else {
        0.0
    };

    Some(StatsSummary {
        count,
        min,
        max,
        mean,
        median,
        cv_percent,
        stable: count >= 2 && cv_percent < 3.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarize_empty_or_invalid_returns_none() {
        assert!(summarize(&[]).is_none());
        assert!(summarize(&[f64::NAN, -1.0, f64::INFINITY]).is_none());
    }

    #[test]
    fn summarize_stable_samples() {
        let s = summarize(&[100.0, 101.0, 99.5]).unwrap();
        assert_eq!(s.count, 3);
        assert_eq!(s.min, 99.5);
        assert_eq!(s.max, 101.0);
        assert_eq!(s.median, 100.0);
        assert!(s.cv_percent < 1.0);
        assert!(s.stable);
    }

    #[test]
    fn summarize_unstable_samples() {
        let s = summarize(&[100.0, 120.0, 80.0]).unwrap();
        assert_eq!(s.median, 100.0);
        assert!(s.cv_percent > 10.0);
        assert!(!s.stable);
    }
}
