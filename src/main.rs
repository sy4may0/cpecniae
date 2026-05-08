mod stock_forecast;
mod tabula;
mod kaneget;

use crate::stock_forecast::{PretiumMensilis, monte_carlo_forecast};
use crate::tabula::{Mensis, Tabula};
use crate::kaneget::kaneget;
use chrono::Datelike;
use clap::Parser;


#[derive(Parser, Debug)]
#[command(about = "Monte Carlo forecast for monthly stock prices")]
struct Args {
    #[arg(long)]
    stock_data: String,

    #[arg(long)]
    end_year: i32,

    #[arg(long)]
    simulations: u32,

    /// インフレ率 (年率, 例: 2% なら 0.02)
    #[arg(long, default_value_t = 0.0)]
    inflation: f64,

    /// 初期投資額
    #[arg(long, default_value_t = 0.0)]
    initial: f64,

    /// 毎月の積立額
    #[arg(long, default_value_t = 0.0)]
    monthly: f64,

    /// 年率手数料 (例: 0.1% なら 0.001)
    #[arg(long = "annual_fee_rate", default_value_t = 0.0)]
    annual_fee_rate: f64,
}

fn main() {
    let args = Args::parse();

    let tabula = Tabula::new(&args.stock_data).expect("CSVファイルの読み込みに失敗しました");

    let dies = tabula.tabula_dies();
    let primus = dies.iter().min().expect("CSVに日付データがありません");
    let finis = dies.iter().max().expect("CSVに日付データがありません");

    let mut menses: Vec<Mensis> = Vec::new();
    let mut annus = primus.year();
    let mut mensis = primus.month();
    let annus_finis = finis.year();
    let mensis_finis = finis.month();

    loop {
        menses.push(Mensis::new(annus, mensis));
        if annus == annus_finis && mensis == mensis_finis {
            break;
        }
        if mensis == 12 {
            annus += 1;
            mensis = 1;
        } else {
            mensis += 1;
        }
    }

    let pretium_menstruam: Vec<PretiumMensilis> = menses
        .into_iter()
        .filter_map(|m| {
            let annus = m.annus;
            let mensis = m.mensis;
            tabula
                .pretium_clausum_m(m)
                .map(|p| PretiumMensilis::new(annus, mensis, p))
        })
        .collect();

    let forecast = monte_carlo_forecast(
        pretium_menstruam,
        args.end_year,
        args.simulations,
        args.inflation,
    );

    let kane_result = kaneget(
        args.initial,
        args.monthly,
        args.annual_fee_rate,
        forecast,
        args.inflation,
    );

    let numerus_mensium = kane_result.p50.len();
    for i in 0..numerus_mensium {
        let p5 = &kane_result.p5[i];
        let p25 = &kane_result.p25[i];
        let p50 = &kane_result.p50[i];
        let p75 = &kane_result.p75[i];
        let p95 = &kane_result.p95[i];
        let med = &kane_result.median[i];

        println!("{}-{:02} :", p50.year, p50.month);
        println!("    p5:  {:>15.2} {:>15.2}", p5.nominal_assets, p5.real_assets);
        println!("    p25: {:>15.2} {:>15.2}", p25.nominal_assets, p25.real_assets);
        println!("    p50: {:>15.2} {:>15.2}", p50.nominal_assets, p50.real_assets);
        println!("    p75: {:>15.2} {:>15.2}", p75.nominal_assets, p75.real_assets);
        println!("    p95: {:>15.2} {:>15.2}", p95.nominal_assets, p95.real_assets);
        println!("    med: {:>15.2} {:>15.2}", med.nominal_assets, med.real_assets);
    }
}
