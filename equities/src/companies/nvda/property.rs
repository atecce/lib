//! NVIDIA's property and equipment by category, as its note prints them
//! (filed_property.rs, from property.spec): fiscal 2007 to now, its
//! categories regrouped in fiscal 2022.

use chrono::NaiveDate;

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyAndEquipment {
    pub date: NaiveDate,
    /// From fiscal 2007.
    pub land: Option<f64>,
    /// To fiscal 2021.
    pub building: Option<f64>,
    pub leasehold_improvements: Option<f64>,
    pub office_furniture_and_equipment: Option<f64>,
    pub software_and_licenses: Option<f64>,
    pub computer_equipment: Option<f64>,
    pub test_equipment: Option<f64>,
    pub capital_leases: Option<f64>,
    /// Fiscal 2021's alone.
    pub computer_equipment_and_software: Option<f64>,
    /// From fiscal 2022: buildings, leasehold improvements and furniture;
    /// equipment, compute hardware and software.
    pub buildings_leasehold_improvements_and_furniture: Option<f64>,
    pub equipment_compute_hardware_and_software: Option<f64>,
    pub construction_in_process: f64,
    pub gross: f64,
    pub accumulated_depreciation: f64,
    pub net: f64,
}

impl crate::disclosures::PropertyAndEquipment for PropertyAndEquipment {
    fn date(&self) -> NaiveDate { self.date }
    fn categories(&self) -> f64 {
        self.land.unwrap_or(0.0) + self.construction_in_process
            + [self.building, self.leasehold_improvements, self.office_furniture_and_equipment, self.software_and_licenses,
               self.computer_equipment, self.test_equipment, self.capital_leases, self.computer_equipment_and_software,
               self.buildings_leasehold_improvements_and_furniture, self.equipment_compute_hardware_and_software]
                .iter().flatten().sum::<f64>()
    }
    fn gross(&self) -> f64 { self.gross }
    fn accumulated_depreciation(&self) -> f64 { self.accumulated_depreciation }
    fn net(&self) -> f64 { self.net }
}
