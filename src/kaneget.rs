// モンテカルロシミュレーションから投資額に対する将来価値を計算する。

use crate::stock_forecast::{PretiumMensilisResult, Forecast};


#[derive(Clone, Debug)]
pub struct KaneResult {
    pub p5: Vec<Kane>,
    pub p25: Vec<Kane>,
    pub p50: Vec<Kane>,
    pub p75: Vec<Kane>,
    pub p95: Vec<Kane>,
    pub median: Vec<Kane>,
}

impl KaneResult {
    pub fn new(p5: Vec<Kane>, p25: Vec<Kane>, p50: Vec<Kane>, p75: Vec<Kane>, p95: Vec<Kane>, median: Vec<Kane>) -> Self {
        Self { p5, p25, p50, p75, p95, median }
    }
}

#[derive(Clone, Debug)]
pub struct Kane {
    pub year: i32,
    pub month: u32,
    pub nominal_assets: f64,
    pub real_assets: f64,
}

impl Kane {
    pub fn new(year: i32, month: u32, nominal_assets: f64, real_assets: f64) -> Self {
        Self { year, month, nominal_assets, real_assets }
    }
}

pub fn kaneget(
    initial_investment: f64, // 初期投資額
    monthly_investment: f64, // 毎月の投資額
    annual_fee_rate: f64, // 年率手数料
    financial_forecast: Forecast, // 金融商品の将来価値予測
    inflation_rate: f64, // 年率インフレ率
) -> KaneResult {
    let p5 = kaneget_from_forecast(financial_forecast.p5, initial_investment, monthly_investment, annual_fee_rate, inflation_rate);
    let p25 = kaneget_from_forecast(financial_forecast.p25, initial_investment, monthly_investment, annual_fee_rate, inflation_rate);
    let p50 = kaneget_from_forecast(financial_forecast.p50, initial_investment, monthly_investment, annual_fee_rate, inflation_rate);
    let p75 = kaneget_from_forecast(financial_forecast.p75, initial_investment, monthly_investment, annual_fee_rate, inflation_rate);
    let p95 = kaneget_from_forecast(financial_forecast.p95, initial_investment, monthly_investment, annual_fee_rate, inflation_rate);
    let median = kaneget_from_forecast(financial_forecast.median, initial_investment, monthly_investment, annual_fee_rate, inflation_rate);
    KaneResult::new(p5, p25, p50, p75, p95, median)
}

fn kaneget_from_forecast(
    data: Vec<PretiumMensilisResult>,
    initial_investment: f64,
    monthly_investment: f64,
    annual_fee_rate: f64,
    inflation_rate: f64,
) -> Vec<Kane> {
    let mut result = Vec::new();
    let mut nominal_assets = initial_investment;
    let mut real_assets = initial_investment;

    let monthly_inflation = (1.0 + inflation_rate).powf(1.0 / 12.0);
    let mut inflation = 1.0;
    for i in 0..data.len() {
        inflation *= monthly_inflation;

        nominal_assets += monthly_investment;
        real_assets += monthly_investment / inflation;

        nominal_assets *= 1.0 + data[i].n_ratio;
        real_assets *= 1.0 + data[i].r_ratio;
        nominal_assets *= 1.0 - annual_fee_rate / 12.0;
        real_assets *= 1.0 - annual_fee_rate / 12.0;
        result.push(Kane::new(data[i].annus, data[i].mensis, nominal_assets, real_assets));
    }
    result
}
