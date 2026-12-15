# NVIDIA's property and equipment by category
# (companies::nvda::property::PropertyAndEquipment), each 10-K's, as
# filed. The gross total is unlabelled to fiscal 2021.
struct  super::property::PropertyAndEquipment
fn      property_and_equipment
from    ^(Land|Test equipment|Software)$
to      ^Total property and equipment, net$
has     ^Accumulated depreciation
scale   auto

land?                                    ^Land$
building?                                ^Buildings?$
leasehold_improvements?                  ^Leasehold improvements$
office_furniture_and_equipment?          ^Office furniture and equipment$
software_and_licenses?                   ^Software( and licenses)?$
computer_equipment?                      ^Computer equipment$
test_equipment?                          ^Test equipment$
capital_leases?                          ^Capital leases$
computer_equipment_and_software?         ^Computer equipment and software$
buildings_leasehold_improvements_and_furniture?  ^Buildings, leasehold improvements,? and furniture$
equipment_compute_hardware_and_software?  ^Equipment, compute hardware,? and software$
construction_in_process                  ^Construction in process$
gross                                    ^Total property and equipment, gross$ || ^Total$
accumulated_depreciation                 ^Accumulated depreciation.*$
net                                      ^Total property and equipment, net$
