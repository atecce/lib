# Apple's property, plant and equipment by category
# (companies::aapl::property::PropertyAndEquipment), each 10-Q's and
# 10-K's, as filed. The gross total is unlabelled before fiscal 2013.
struct  super::property::PropertyAndEquipment
fn      property_and_equipment
from    ^Land and buildings$
to      ^(Total property, plant,? and equipment, net|Net property, plant,? and equipment)$
has     ^Accumulated depreciation
scale   auto

land_and_buildings                       ^Land and buildings$
machinery_equipment_and_internal_use_software  ^Machinery, equipment,? and internal-use software$ || ^Machinery and equipment$
internal_use_software?                   ^Internal-use software$
office_furniture_and_equipment?          ^Office furniture and equipment$
leasehold_improvements                   ^Leasehold improvements$
gross?                                   ^Gross property, plant,? and equipment$ || ^Total$
accumulated_depreciation                 ^Accumulated depreciation.*$
net                                      ^(Total property, plant,? and equipment, net|Net property, plant,? and equipment)$
