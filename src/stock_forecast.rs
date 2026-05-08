// モンテカルロで先の予測を立てる。
// リターン生成にはブートストラップ法 (過去の対数リターンから戻し置きで再抽出) を用いる。
//
// インフレ調整について:
//   ブートストラップで生成される将来パスは「名目」価格 (n_pretium)。
//   実質価格 (r_pretium) は、将来時点の名目価格を予測開始時点の購買力に
//   割り戻したもの。月次インフレ率 i_m を年率 i_a から
//       i_m = (1 + i_a)^(1/12) - 1
//   で導出し、開始時点から k 月後の実質価格を
//       r_pretium = n_pretium / (1 + i_m)^k
//   として計算する。等価的に「リターンからインフレ分を差し引く」操作と一致する。

use rand::seq::SliceRandom;
use rand::thread_rng;

#[derive(Clone, Debug)]
pub struct PretiumMensilis {
    pub annus: i32,
    pub mensis: u32,
    pub pretium: f64,
}

impl PretiumMensilis {
    pub fn new(annus: i32, mensis: u32, pretium: f64) -> Self {
        Self {
            annus,
            mensis,
            pretium,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PretiumMensilisResult {
    pub annus: i32,
    pub mensis: u32,
    /// インフレを考慮しない値 (名目価格)
    pub n_pretium: f64,
    /// インフレを考慮した値 (実質価格、予測開始時点の購買力に割り戻し)
    pub r_pretium: f64,
    /// 名目単純リターン (株価増加率, growth)。前月名目価格 p0 に対し (p1 - p0) / p0。
    /// 予測開始時点 (k = 0) は前月が存在しないため 0.0 とする。
    pub n_ratio: f64,
    /// 実質単純リターン (インフレ調整後の株価増加率)。
    /// Fisher の関係 r_ratio = (1 + n_ratio) / (1 + i_m) - 1 で算出。
    /// 予測開始時点 (k = 0) は 0.0。
    pub r_ratio: f64,
}

impl PretiumMensilisResult {
    pub fn new(
        annus: i32,
        mensis: u32,
        n_pretium: f64,
        r_pretium: f64,
        n_ratio: f64,
        r_ratio: f64,
    ) -> Self {
        Self {
            annus,
            mensis,
            n_pretium,
            r_pretium,
            n_ratio,
            r_ratio,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Forecast {
    pub p5: Vec<PretiumMensilisResult>,
    pub p25: Vec<PretiumMensilisResult>,
    pub p50: Vec<PretiumMensilisResult>,
    pub p75: Vec<PretiumMensilisResult>,
    pub p95: Vec<PretiumMensilisResult>,
    pub median: Vec<PretiumMensilisResult>,
}

fn next_mensis(annus: i32, mensis: u32) -> (i32, u32) {
    if mensis == 12 {
        (annus + 1, 1)
    } else {
        (annus, mensis + 1)
    }
}

pub fn monte_carlo_forecast(
    pretium_menstruam: Vec<PretiumMensilis>,
    annus_finis: i32,
    numerus_simulationis: u32,
    inflation_annua: f64,
) -> Forecast {
    let simulationes = monte_carlo_simulationes(
        pretium_menstruam,
        annus_finis,
        numerus_simulationis,
        inflation_annua,
    );

    forecast_from_simulationes(&simulationes)
}

fn monte_carlo_simulationes(
    pretium_menstruam: Vec<PretiumMensilis>,
    annus_finis: i32,
    numerus_simulationis: u32,
    inflation_annua: f64,
) -> Vec<Vec<PretiumMensilisResult>> {
    let finis = pretium_menstruam.last().unwrap();
    // annus は i32 / mensis は u32 なので、計算は i32 に揃えてからループ用に変換する
    let numerus_mensium_i32 = (annus_finis - finis.annus) * 12 + (12 - finis.mensis as i32);
    let numerus_mensium: usize = numerus_mensium_i32.max(0) as usize;

    // 過去の月次対数リターンを計算 (ブートストラップの母集団)
    let mut reditus: Vec<f64> = Vec::with_capacity(pretium_menstruam.len().saturating_sub(1));

    for i in 1..pretium_menstruam.len() {
        let p0 = pretium_menstruam[i - 1].pretium;
        let p1 = pretium_menstruam[i].pretium;

        let r = (p1 / p0).ln();
        reditus.push(r);
    }

    assert!(
        !reditus.is_empty(),
        "ブートストラップに必要な過去リターンが取得できませんでした (データが不足しています)"
    );

    // 年率インフレ率を月次の幾何成長率へ変換
    let inflation_mensilis: f64 = (1.0_f64 + inflation_annua).powf(1.0_f64 / 12.0_f64) - 1.0_f64;

    let mut rng = thread_rng();
    let mut simulationes = Vec::with_capacity(numerus_simulationis as usize);

    for _ in 0..numerus_simulationis {
        let mut annus = finis.annus;
        let mut mensis = finis.mensis;
        let mut pretium = finis.pretium;
        let mut via = Vec::<PretiumMensilisResult>::with_capacity(numerus_mensium + 1);

        // 開始時点 (k = 0) は名目 = 実質、リターンは未発生 (0.0)
        via.push(PretiumMensilisResult::new(
            annus, mensis, pretium, pretium, 0.0_f64, 0.0_f64,
        ));

        for k in 1..=numerus_mensium {
            // 過去の対数リターン集合から戻し置きで 1 つサンプリング (i.i.d. ブートストラップ)
            let r = *reditus
                .choose(&mut rng)
                .expect("reditus は事前に空でないことを確認済み");
            // 対数リターン r に対する名目単純リターン (= 当月の株価増加率)
            let n_ratio = r.exp() - 1.0_f64;
            // 実質リターン (Fisher): r_ratio = (1 + n_ratio) / (1 + i_m) - 1
            let r_ratio = (1.0_f64 + n_ratio) / (1.0_f64 + inflation_mensilis) - 1.0_f64;
            pretium *= r.exp();

            let (a, m) = next_mensis(annus, mensis);
            annus = a;
            mensis = m;

            // 実質価格: 名目価格を開始時点の購買力に割り戻し
            let deflator = (1.0_f64 + inflation_mensilis).powi(k as i32);
            let r_pretium = pretium / deflator;

            via.push(PretiumMensilisResult::new(
                annus, mensis, pretium, r_pretium, n_ratio, r_ratio,
            ));
        }

        simulationes.push(via);
    }

    simulationes
}

fn forecast_from_simulationes(simulationes: &[Vec<PretiumMensilisResult>]) -> Forecast {
    assert!(
        !simulationes.is_empty(),
        "シミュレーション結果が空です (numerus_simulationis は 1 以上にしてください)"
    );

    let numerus_mensium = simulationes[0].len();
    assert!(
        simulationes.iter().all(|via| via.len() == numerus_mensium),
        "シミュレーション結果の月数が一致しません"
    );

    let p5 = percentile_via(simulationes, 0.05_f64);
    let p25 = percentile_via(simulationes, 0.25_f64);
    let p50 = percentile_via(simulationes, 0.50_f64);
    let p75 = percentile_via(simulationes, 0.75_f64);
    let p95 = percentile_via(simulationes, 0.95_f64);
    let median = percentile_via(simulationes, 0.50_f64);

    Forecast {
        p5,
        p25,
        p50,
        p75,
        p95,
        median,
    }
}

fn percentile_via(
    simulationes: &[Vec<PretiumMensilisResult>],
    percentile: f64,
) -> Vec<PretiumMensilisResult> {
    let numerus_mensium = simulationes[0].len();
    let mut via = Vec::with_capacity(numerus_mensium);
    let mut n_pretium_prius: Option<f64> = None;
    let mut r_pretium_prius: Option<f64> = None;

    for index_mensis in 0..numerus_mensium {
        let primus = &simulationes[0][index_mensis];
        let mut n_pretia = Vec::with_capacity(simulationes.len());
        let mut r_pretia = Vec::with_capacity(simulationes.len());

        for simulatio in simulationes {
            let pretium = &simulatio[index_mensis];
            n_pretia.push(pretium.n_pretium);
            r_pretia.push(pretium.r_pretium);
        }

        n_pretia.sort_by(|a, b| a.total_cmp(b));
        r_pretia.sort_by(|a, b| a.total_cmp(b));

        let n_pretium = percentile_ex_ordinatis(&n_pretia, percentile);
        let r_pretium = percentile_ex_ordinatis(&r_pretia, percentile);
        let n_ratio = n_pretium_prius.map_or(0.0_f64, |prius| n_pretium / prius - 1.0_f64);
        let r_ratio = r_pretium_prius.map_or(0.0_f64, |prius| r_pretium / prius - 1.0_f64);

        via.push(PretiumMensilisResult::new(
            primus.annus,
            primus.mensis,
            n_pretium,
            r_pretium,
            n_ratio,
            r_ratio,
        ));

        n_pretium_prius = Some(n_pretium);
        r_pretium_prius = Some(r_pretium);
    }

    via
}

fn percentile_ex_ordinatis(valores: &[f64], percentile: f64) -> f64 {
    debug_assert!(!valores.is_empty());
    debug_assert!((0.0_f64..=1.0_f64).contains(&percentile));

    if valores.len() == 1 {
        return valores[0];
    }

    let positio = percentile * (valores.len() - 1) as f64;
    let inferior = positio.floor() as usize;
    let superior = positio.ceil() as usize;

    if inferior == superior {
        valores[inferior]
    } else {
        let pondus_superior = positio - inferior as f64;
        valores[inferior] * (1.0_f64 - pondus_superior) + valores[superior] * pondus_superior
    }
}
