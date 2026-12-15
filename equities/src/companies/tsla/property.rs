//! Tesla's property, plant and equipment by category, as its note prints
//! them (filed_property.rs, from property.spec): 2010 to now, its
//! categories regrouped at the end of 2016.

use chrono::NaiveDate;

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyAndEquipment {
    pub date: NaiveDate,
    /// "Land and buildings"; to 2016, "Land", its buildings apart.
    pub land_and_buildings: Option<f64>,
    /// "Building and building improvements", to 2016.
    pub building_and_building_improvements: Option<f64>,
    /// "Machinery, equipment, vehicles and office furniture" (and its
    /// wordings before).
    pub machinery_equipment_vehicles_and_office_furniture: Option<f64>,
    pub tooling: f64,
    pub leasehold_improvements: f64,
    /// "Computer equipment, hardware and software" (and before).
    pub computer_equipment_hardware_and_software: Option<f64>,
    /// From 2024 (printed "SI infrastructure" once, in 2026).
    pub ai_infrastructure: Option<f64>,
    /// 2010's alone.
    pub operating_lease_vehicles: Option<f64>,
    /// 2016-17's alone.
    pub other: Option<f64>,
    pub construction_in_progress: f64,
    pub gross: f64,
    pub accumulated_depreciation: f64,
    pub net: f64,
}

impl crate::disclosures::PropertyAndEquipment for PropertyAndEquipment {
    fn date(&self) -> NaiveDate { self.date }
    fn categories(&self) -> f64 {
        self.tooling + self.leasehold_improvements + self.construction_in_progress
            + [self.land_and_buildings, self.building_and_building_improvements, self.machinery_equipment_vehicles_and_office_furniture,
               self.computer_equipment_hardware_and_software, self.ai_infrastructure, self.operating_lease_vehicles, self.other]
                .iter().flatten().sum::<f64>()
    }
    fn gross(&self) -> f64 { self.gross }
    fn accumulated_depreciation(&self) -> f64 { self.accumulated_depreciation }
    fn net(&self) -> f64 { self.net }
}
