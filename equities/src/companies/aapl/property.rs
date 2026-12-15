//! Apple's property, plant and equipment by category, as its note prints
//! them (filed_property.rs, from property.spec): 2001 to now.

use chrono::NaiveDate;

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyAndEquipment {
    pub date: NaiveDate,
    pub land_and_buildings: f64,
    /// "Machinery, equipment and internal-use software"; before fiscal
    /// 2003, "Machinery and equipment".
    pub machinery_equipment_and_internal_use_software: f64,
    /// Apart from machinery in fiscal 2002 only.
    pub internal_use_software: Option<f64>,
    /// To fiscal 2012.
    pub office_furniture_and_equipment: Option<f64>,
    pub leasehold_improvements: f64,
    /// Not printed in its first two 10-Qs (2001).
    pub gross: Option<f64>,
    pub accumulated_depreciation: f64,
    pub net: f64,
}

impl crate::disclosures::PropertyAndEquipment for PropertyAndEquipment {
    fn date(&self) -> NaiveDate { self.date }
    fn categories(&self) -> f64 {
        self.land_and_buildings + self.machinery_equipment_and_internal_use_software + self.leasehold_improvements
            + self.internal_use_software.unwrap_or(0.0) + self.office_furniture_and_equipment.unwrap_or(0.0)
    }
    fn gross(&self) -> f64 { self.gross.unwrap_or_else(|| self.categories()) }
    fn accumulated_depreciation(&self) -> f64 { self.accumulated_depreciation }
    fn net(&self) -> f64 { self.net }
}
