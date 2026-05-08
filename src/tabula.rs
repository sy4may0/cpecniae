// Read the stock data from the csv file
use chrono::NaiveDate;
use csv::Reader;
use serde::Deserialize;
use std::collections::HashMap;
use std::iter;

#[derive(Debug, Clone, Deserialize)]
struct Actio {
    #[serde(rename = "Date")]
    dies: NaiveDate,
    #[serde(rename = "Close")]
    pretium_clausum: f64,
    #[serde(rename = "High")]
    altum: f64,
    #[serde(rename = "Low")]
    humile: f64,
    #[serde(rename = "Open")]
    pretium_apertum: f64,
    #[serde(rename = "Volume")]
    volumen: u64,
}

pub struct Tabula {
    h_actiones: HashMap<String, Actio>,
}

pub struct Mensis {
    pub annus: i32,
    pub mensis: u32,
}

impl Mensis {
    pub fn new(annus: i32, mensis: u32) -> Self {
        Self { annus, mensis }
    }

    pub fn primus(&self) -> NaiveDate {
        NaiveDate::from_ymd_opt(self.annus, self.mensis, 1).unwrap()
    }

    pub fn finis(&self) -> NaiveDate {
        let next = if self.mensis == 12 {
            NaiveDate::from_ymd_opt(self.annus + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(self.annus, self.mensis + 1, 1).unwrap()
        };

        next - chrono::Duration::days(1)
    }
}

impl Tabula {
    pub fn new(filename: &str) -> Result<Self, csv::Error> {
        let actiones = legere_tabulam(filename)?;
        let h_actiones = construere_hashmap(&actiones);
        Ok(Self { h_actiones })
    }

    pub fn pretium_clausum(&self, dies: NaiveDate) -> Option<f64> {
        let key = clavis_diei(dies);
        let actio = self.h_actiones.get(&key)?;
        Some(actio.pretium_clausum)
    }

    pub fn pretium_clausum_m(&self, mensis: Mensis) -> Option<f64> {
        // 指定月の最後の日付で、値があるActioを探す
        let last_day = mensis.finis();
        let primus = mensis.primus();

        iter::successors(Some(last_day), |d| d.pred_opt())
            .take_while(|d| *d >= primus)
            .find_map(|d| {
                self.h_actiones
                    .get(&clavis_diei(d))
                    .map(|a| a.pretium_clausum)
            })
    }

    pub fn altum(&self, dies: NaiveDate) -> Option<f64> {
        let key = clavis_diei(dies);
        let actio = self.h_actiones.get(&key)?;
        Some(actio.altum)
    }

    pub fn altum_m(&self, mensis: Mensis) -> Option<f64> {
        let last_day = mensis.finis();
        let primus = mensis.primus();

        iter::successors(Some(last_day), |d| d.pred_opt())
            .take_while(|d| *d >= primus)
            .find_map(|d| self.h_actiones.get(&clavis_diei(d)).map(|a| a.altum))
    }

    pub fn humile(&self, dies: NaiveDate) -> Option<f64> {
        let key = clavis_diei(dies);
        let actio = self.h_actiones.get(&key)?;
        Some(actio.humile)
    }

    pub fn humile_m(&self, mensis: Mensis) -> Option<f64> {
        let last_day = mensis.finis();
        let primus = mensis.primus();

        iter::successors(Some(last_day), |d| d.pred_opt())
            .take_while(|d| *d >= primus)
            .find_map(|d| self.h_actiones.get(&clavis_diei(d)).map(|a| a.humile))
    }

    pub fn pretium_apertum(&self, dies: NaiveDate) -> Option<f64> {
        let key = clavis_diei(dies);
        let actio = self.h_actiones.get(&key)?;
        Some(actio.pretium_apertum)
    }

    pub fn pretium_apertum_m(&self, mensis: Mensis) -> Option<f64> {
        let last_day = mensis.finis();
        let primus = mensis.primus();

        iter::successors(Some(last_day), |d| d.pred_opt())
            .take_while(|d| *d >= primus)
            .find_map(|d| {
                self.h_actiones
                    .get(&clavis_diei(d))
                    .map(|a| a.pretium_apertum)
            })
    }

    pub fn volumen(&self, dies: NaiveDate) -> Option<u64> {
        let key = clavis_diei(dies);
        let actio = self.h_actiones.get(&key)?;
        Some(actio.volumen)
    }

    pub fn volumen_m(&self, mensis: Mensis) -> Option<u64> {
        let last_day = mensis.finis();
        let primus = mensis.primus();

        iter::successors(Some(last_day), |d| d.pred_opt())
            .take_while(|d| *d >= primus)
            .find_map(|d| self.h_actiones.get(&clavis_diei(d)).map(|a| a.volumen))
    }

    pub fn tabula_dies(&self) -> Vec<NaiveDate> {
        self.h_actiones.values().map(|actio| actio.dies).collect()
    }
}

fn legere_tabulam(filename: &str) -> Result<Vec<Actio>, csv::Error> {
    let mut reader = Reader::from_path(filename)?;
    reader.deserialize().collect()
}

fn construere_hashmap(actiones: &[Actio]) -> HashMap<String, Actio> {
    actiones
        .iter()
        .map(|actio| (clavis_diei(actio.dies), actio.clone()))
        .collect()
}

fn clavis_diei(dies: NaiveDate) -> String {
    dies.format("%Y%m%d").to_string()
}
