# Tesla's property, plant and equipment by category
# (companies::tsla::property::PropertyAndEquipment), each 10-Q's and
# 10-K's, as filed. Its gross total is unlabelled to 2025, and to 2014
# its net is "Total".
struct  super::property::PropertyAndEquipment
fn      property_and_equipment
from    ^(Machinery|Land|Tooling|Building|Construction|Computer|Leasehold)\b.*$
to      ^(Property, plant and equipment, net|Total)$
has     ^(Less: )?Accumulated depreciation
has     ^Tooling$
scale   auto

land_and_buildings?                      ^Land and buildings$ || ^Land$
building_and_building_improvements?      ^Bu(i)?lding and building improvements$
machinery_equipment_vehicles_and_office_furniture?  ^(Office furniture, machinery|Machinery)\b.*$
tooling                                  ^Tooling$
leasehold_improvements                   ^Leasehold improvements$
computer_equipment_hardware_and_software?  ^Computer equipment\b.*$
ai_infrastructure?                       ^(AI|SI) infrastructure$
operating_lease_vehicles?                ^Operating lease vehicles$
other?                                   ^Other$
construction_in_progress                 ^Construction in progress$
gross                                    ^Property, plant and equipment$ || ^Total$@1/2 || ^Total$@1/1
accumulated_depreciation                 ^(Less: )?Accumulated depreciation.*$
net                                      ^Property, plant and equipment, net$ || ^Total$@2/2
