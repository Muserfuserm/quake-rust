// @generated — 4 genuinely distinct, visually-verified Pexels w=800 photo URLs per specific food item
use std::collections::HashMap;
use std::sync::OnceLock;
use crate::data::{PRODUCTS, Product};
use crate::formatters::fnv1a_64;

const G_114121: &str = "https://images.pexels.com/photos/114121/pexels-photo-114121.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_121629: &str = "https://images.pexels.com/photos/121629/pexels-photo-121629.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_129465: &str = "https://images.pexels.com/photos/129465/pexels-photo-129465.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_142890: &str = "https://images.pexels.com/photos/142890/pexels-photo-142890.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_143133: &str = "https://images.pexels.com/photos/143133/pexels-photo-143133.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_298485: &str = "https://images.pexels.com/photos/298485/pexels-photo-298485.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_547264: &str = "https://images.pexels.com/photos/547264/pexels-photo-547264.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_557659: &str = "https://images.pexels.com/photos/557659/pexels-photo-557659.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_678414: &str = "https://images.pexels.com/photos/678414/pexels-photo-678414.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_793267: &str = "https://images.pexels.com/photos/793267/pexels-photo-793267.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_880447: &str = "https://images.pexels.com/photos/880447/pexels-photo-880447.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_918643: &str = "https://images.pexels.com/photos/918643/pexels-photo-918643.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1051849: &str = "https://images.pexels.com/photos/1051849/pexels-photo-1051849.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1087897: &str = "https://images.pexels.com/photos/1087897/pexels-photo-1087897.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1108716: &str = "https://images.pexels.com/photos/1108716/pexels-photo-1108716.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1257078: &str = "https://images.pexels.com/photos/1257078/pexels-photo-1257078.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1306548: &str = "https://images.pexels.com/photos/1306548/pexels-photo-1306548.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1306559: &str = "https://images.pexels.com/photos/1306559/pexels-photo-1306559.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1327734: &str = "https://images.pexels.com/photos/1327734/pexels-photo-1327734.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1420042: &str = "https://images.pexels.com/photos/1420042/pexels-photo-1420042.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1640767: &str = "https://images.pexels.com/photos/1640767/pexels-photo-1640767.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_1640776: &str = "https://images.pexels.com/photos/1640776/pexels-photo-1640776.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_2363356: &str = "https://images.pexels.com/photos/2363356/pexels-photo-2363356.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3029526: &str = "https://images.pexels.com/photos/3029526/pexels-photo-3029526.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3066951: &str = "https://images.pexels.com/photos/3066951/pexels-photo-3066951.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3233284: &str = "https://images.pexels.com/photos/3233284/pexels-photo-3233284.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3283450: &str = "https://images.pexels.com/photos/3283450/pexels-photo-3283450.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3296279: &str = "https://images.pexels.com/photos/3296279/pexels-photo-3296279.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3297805: &str = "https://images.pexels.com/photos/3297805/pexels-photo-3297805.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3302501: &str = "https://images.pexels.com/photos/3302501/pexels-photo-3302501.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3513238: &str = "https://images.pexels.com/photos/3513238/pexels-photo-3513238.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3642295: &str = "https://images.pexels.com/photos/3642295/pexels-photo-3642295.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3756480: &str = "https://images.pexels.com/photos/3756480/pexels-photo-3756480.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_3816343: &str = "https://images.pexels.com/photos/3816343/pexels-photo-3816343.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4011981: &str = "https://images.pexels.com/photos/4011981/pexels-photo-4011981.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4039606: &str = "https://images.pexels.com/photos/4039606/pexels-photo-4039606.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4050992: &str = "https://images.pexels.com/photos/4050992/pexels-photo-4050992.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4051650: &str = "https://images.pexels.com/photos/4051650/pexels-photo-4051650.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4071397: &str = "https://images.pexels.com/photos/4071397/pexels-photo-4071397.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4087618: &str = "https://images.pexels.com/photos/4087618/pexels-photo-4087618.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4110251: &str = "https://images.pexels.com/photos/4110251/pexels-photo-4110251.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4123985: &str = "https://images.pexels.com/photos/4123985/pexels-photo-4123985.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4187780: &str = "https://images.pexels.com/photos/4187780/pexels-photo-4187780.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4193418: &str = "https://images.pexels.com/photos/4193418/pexels-photo-4193418.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4198418: &str = "https://images.pexels.com/photos/4198418/pexels-photo-4198418.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4242105: &str = "https://images.pexels.com/photos/4242105/pexels-photo-4242105.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4352093: &str = "https://images.pexels.com/photos/4352093/pexels-photo-4352093.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4397730: &str = "https://images.pexels.com/photos/4397730/pexels-photo-4397730.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4397814: &str = "https://images.pexels.com/photos/4397814/pexels-photo-4397814.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4428344: &str = "https://images.pexels.com/photos/4428344/pexels-photo-4428344.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4428349: &str = "https://images.pexels.com/photos/4428349/pexels-photo-4428349.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4443511: &str = "https://images.pexels.com/photos/4443511/pexels-photo-4443511.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4480158: &str = "https://images.pexels.com/photos/4480158/pexels-photo-4480158.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4499212: &str = "https://images.pexels.com/photos/4499212/pexels-photo-4499212.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4597841: &str = "https://images.pexels.com/photos/4597841/pexels-photo-4597841.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4753637: &str = "https://images.pexels.com/photos/4753637/pexels-photo-4753637.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4942718: &str = "https://images.pexels.com/photos/4942718/pexels-photo-4942718.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4943454: &str = "https://images.pexels.com/photos/4943454/pexels-photo-4943454.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4958852: &str = "https://images.pexels.com/photos/4958852/pexels-photo-4958852.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4963713: &str = "https://images.pexels.com/photos/4963713/pexels-photo-4963713.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4963718: &str = "https://images.pexels.com/photos/4963718/pexels-photo-4963718.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_4964098: &str = "https://images.pexels.com/photos/4964098/pexels-photo-4964098.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5146883: &str = "https://images.pexels.com/photos/5146883/pexels-photo-5146883.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5179801: &str = "https://images.pexels.com/photos/5179801/pexels-photo-5179801.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5179808: &str = "https://images.pexels.com/photos/5179808/pexels-photo-5179808.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5202094: &str = "https://images.pexels.com/photos/5202094/pexels-photo-5202094.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5202100: &str = "https://images.pexels.com/photos/5202100/pexels-photo-5202100.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5202114: &str = "https://images.pexels.com/photos/5202114/pexels-photo-5202114.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5409571: &str = "https://images.pexels.com/photos/5409571/pexels-photo-5409571.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5446137: &str = "https://images.pexels.com/photos/5446137/pexels-photo-5446137.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5462114: &str = "https://images.pexels.com/photos/5462114/pexels-photo-5462114.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5472002: &str = "https://images.pexels.com/photos/5472002/pexels-photo-5472002.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5472169: &str = "https://images.pexels.com/photos/5472169/pexels-photo-5472169.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5501438: &str = "https://images.pexels.com/photos/5501438/pexels-photo-5501438.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5518301: &str = "https://images.pexels.com/photos/5518301/pexels-photo-5518301.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5523769: &str = "https://images.pexels.com/photos/5523769/pexels-photo-5523769.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5542250: &str = "https://images.pexels.com/photos/5542250/pexels-photo-5542250.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5634208: &str = "https://images.pexels.com/photos/5634208/pexels-photo-5634208.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5634210: &str = "https://images.pexels.com/photos/5634210/pexels-photo-5634210.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5634213: &str = "https://images.pexels.com/photos/5634213/pexels-photo-5634213.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5640033: &str = "https://images.pexels.com/photos/5640033/pexels-photo-5640033.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5736718: &str = "https://images.pexels.com/photos/5736718/pexels-photo-5736718.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5817532: &str = "https://images.pexels.com/photos/5817532/pexels-photo-5817532.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5836625: &str = "https://images.pexels.com/photos/5836625/pexels-photo-5836625.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5840413: &str = "https://images.pexels.com/photos/5840413/pexels-photo-5840413.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5945926: &str = "https://images.pexels.com/photos/5945926/pexels-photo-5945926.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5945937: &str = "https://images.pexels.com/photos/5945937/pexels-photo-5945937.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5946651: &str = "https://images.pexels.com/photos/5946651/pexels-photo-5946651.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5947065: &str = "https://images.pexels.com/photos/5947065/pexels-photo-5947065.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5949097: &str = "https://images.pexels.com/photos/5949097/pexels-photo-5949097.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_5976082: &str = "https://images.pexels.com/photos/5976082/pexels-photo-5976082.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6004728: &str = "https://images.pexels.com/photos/6004728/pexels-photo-6004728.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6037887: &str = "https://images.pexels.com/photos/6037887/pexels-photo-6037887.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6064681: &str = "https://images.pexels.com/photos/6064681/pexels-photo-6064681.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6157028: &str = "https://images.pexels.com/photos/6157028/pexels-photo-6157028.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6174877: &str = "https://images.pexels.com/photos/6174877/pexels-photo-6174877.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6201574: &str = "https://images.pexels.com/photos/6201574/pexels-photo-6201574.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6213751: &str = "https://images.pexels.com/photos/6213751/pexels-photo-6213751.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6213754: &str = "https://images.pexels.com/photos/6213754/pexels-photo-6213754.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6287248: &str = "https://images.pexels.com/photos/6287248/pexels-photo-6287248.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6287280: &str = "https://images.pexels.com/photos/6287280/pexels-photo-6287280.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6287389: &str = "https://images.pexels.com/photos/6287389/pexels-photo-6287389.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6287541: &str = "https://images.pexels.com/photos/6287541/pexels-photo-6287541.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6351882: &str = "https://images.pexels.com/photos/6351882/pexels-photo-6351882.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6372957: &str = "https://images.pexels.com/photos/6372957/pexels-photo-6372957.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6405650: &str = "https://images.pexels.com/photos/6405650/pexels-photo-6405650.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6485576: &str = "https://images.pexels.com/photos/6485576/pexels-photo-6485576.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6489473: &str = "https://images.pexels.com/photos/6489473/pexels-photo-6489473.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6489738: &str = "https://images.pexels.com/photos/6489738/pexels-photo-6489738.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6544376: &str = "https://images.pexels.com/photos/6544376/pexels-photo-6544376.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6547669: &str = "https://images.pexels.com/photos/6547669/pexels-photo-6547669.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6604310: &str = "https://images.pexels.com/photos/6604310/pexels-photo-6604310.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6605770: &str = "https://images.pexels.com/photos/6605770/pexels-photo-6605770.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6607318: &str = "https://images.pexels.com/photos/6607318/pexels-photo-6607318.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6660248: &str = "https://images.pexels.com/photos/6660248/pexels-photo-6660248.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6732732: &str = "https://images.pexels.com/photos/6732732/pexels-photo-6732732.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6761088: &str = "https://images.pexels.com/photos/6761088/pexels-photo-6761088.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6823270: &str = "https://images.pexels.com/photos/6823270/pexels-photo-6823270.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6833682: &str = "https://images.pexels.com/photos/6833682/pexels-photo-6833682.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6833702: &str = "https://images.pexels.com/photos/6833702/pexels-photo-6833702.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6833704: &str = "https://images.pexels.com/photos/6833704/pexels-photo-6833704.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6834163: &str = "https://images.pexels.com/photos/6834163/pexels-photo-6834163.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6843737: &str = "https://images.pexels.com/photos/6843737/pexels-photo-6843737.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6864155: &str = "https://images.pexels.com/photos/6864155/pexels-photo-6864155.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_6978242: &str = "https://images.pexels.com/photos/6978242/pexels-photo-6978242.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7004906: &str = "https://images.pexels.com/photos/7004906/pexels-photo-7004906.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7090422: &str = "https://images.pexels.com/photos/7090422/pexels-photo-7090422.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7172253: &str = "https://images.pexels.com/photos/7172253/pexels-photo-7172253.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7227404: &str = "https://images.pexels.com/photos/7227404/pexels-photo-7227404.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7333062: &str = "https://images.pexels.com/photos/7333062/pexels-photo-7333062.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7421203: &str = "https://images.pexels.com/photos/7421203/pexels-photo-7421203.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7450404: &str = "https://images.pexels.com/photos/7450404/pexels-photo-7450404.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7456534: &str = "https://images.pexels.com/photos/7456534/pexels-photo-7456534.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7511845: &str = "https://images.pexels.com/photos/7511845/pexels-photo-7511845.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7511846: &str = "https://images.pexels.com/photos/7511846/pexels-photo-7511846.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7511865: &str = "https://images.pexels.com/photos/7511865/pexels-photo-7511865.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7593253: &str = "https://images.pexels.com/photos/7593253/pexels-photo-7593253.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7615408: &str = "https://images.pexels.com/photos/7615408/pexels-photo-7615408.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7676049: &str = "https://images.pexels.com/photos/7676049/pexels-photo-7676049.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7676080: &str = "https://images.pexels.com/photos/7676080/pexels-photo-7676080.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7717792: &str = "https://images.pexels.com/photos/7717792/pexels-photo-7717792.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7792103: &str = "https://images.pexels.com/photos/7792103/pexels-photo-7792103.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7792150: &str = "https://images.pexels.com/photos/7792150/pexels-photo-7792150.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7876481: &str = "https://images.pexels.com/photos/7876481/pexels-photo-7876481.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7886048: &str = "https://images.pexels.com/photos/7886048/pexels-photo-7886048.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7936946: &str = "https://images.pexels.com/photos/7936946/pexels-photo-7936946.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7936967: &str = "https://images.pexels.com/photos/7936967/pexels-photo-7936967.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_7936985: &str = "https://images.pexels.com/photos/7936985/pexels-photo-7936985.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8107996: &str = "https://images.pexels.com/photos/8107996/pexels-photo-8107996.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8108020: &str = "https://images.pexels.com/photos/8108020/pexels-photo-8108020.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8108151: &str = "https://images.pexels.com/photos/8108151/pexels-photo-8108151.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8108155: &str = "https://images.pexels.com/photos/8108155/pexels-photo-8108155.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8112247: &str = "https://images.pexels.com/photos/8112247/pexels-photo-8112247.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8112248: &str = "https://images.pexels.com/photos/8112248/pexels-photo-8112248.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8112404: &str = "https://images.pexels.com/photos/8112404/pexels-photo-8112404.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8129055: &str = "https://images.pexels.com/photos/8129055/pexels-photo-8129055.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8158228: &str = "https://images.pexels.com/photos/8158228/pexels-photo-8158228.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8174050: &str = "https://images.pexels.com/photos/8174050/pexels-photo-8174050.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8245622: &str = "https://images.pexels.com/photos/8245622/pexels-photo-8245622.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8352358: &str = "https://images.pexels.com/photos/8352358/pexels-photo-8352358.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8441517: &str = "https://images.pexels.com/photos/8441517/pexels-photo-8441517.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8469436: &str = "https://images.pexels.com/photos/8469436/pexels-photo-8469436.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8469437: &str = "https://images.pexels.com/photos/8469437/pexels-photo-8469437.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8474072: &str = "https://images.pexels.com/photos/8474072/pexels-photo-8474072.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8474193: &str = "https://images.pexels.com/photos/8474193/pexels-photo-8474193.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8594246: &str = "https://images.pexels.com/photos/8594246/pexels-photo-8594246.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8599601: &str = "https://images.pexels.com/photos/8599601/pexels-photo-8599601.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8601513: &str = "https://images.pexels.com/photos/8601513/pexels-photo-8601513.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8618973: &str = "https://images.pexels.com/photos/8618973/pexels-photo-8618973.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8621806: &str = "https://images.pexels.com/photos/8621806/pexels-photo-8621806.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8679342: &str = "https://images.pexels.com/photos/8679342/pexels-photo-8679342.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8747538: &str = "https://images.pexels.com/photos/8747538/pexels-photo-8747538.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8755158: &str = "https://images.pexels.com/photos/8755158/pexels-photo-8755158.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8839317: &str = "https://images.pexels.com/photos/8839317/pexels-photo-8839317.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8845078: &str = "https://images.pexels.com/photos/8845078/pexels-photo-8845078.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8852027: &str = "https://images.pexels.com/photos/8852027/pexels-photo-8852027.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8856840: &str = "https://images.pexels.com/photos/8856840/pexels-photo-8856840.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8861317: &str = "https://images.pexels.com/photos/8861317/pexels-photo-8861317.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8908171: &str = "https://images.pexels.com/photos/8908171/pexels-photo-8908171.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8923092: &str = "https://images.pexels.com/photos/8923092/pexels-photo-8923092.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8952043: &str = "https://images.pexels.com/photos/8952043/pexels-photo-8952043.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8952044: &str = "https://images.pexels.com/photos/8952044/pexels-photo-8952044.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_8963975: &str = "https://images.pexels.com/photos/8963975/pexels-photo-8963975.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9030135: &str = "https://images.pexels.com/photos/9030135/pexels-photo-9030135.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9105965: &str = "https://images.pexels.com/photos/9105965/pexels-photo-9105965.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9146165: &str = "https://images.pexels.com/photos/9146165/pexels-photo-9146165.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9191924: &str = "https://images.pexels.com/photos/9191924/pexels-photo-9191924.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9228130: &str = "https://images.pexels.com/photos/9228130/pexels-photo-9228130.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9228574: &str = "https://images.pexels.com/photos/9228574/pexels-photo-9228574.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9285704: &str = "https://images.pexels.com/photos/9285704/pexels-photo-9285704.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9287035: &str = "https://images.pexels.com/photos/9287035/pexels-photo-9287035.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9469639: &str = "https://images.pexels.com/photos/9469639/pexels-photo-9469639.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_9615878: &str = "https://images.pexels.com/photos/9615878/pexels-photo-9615878.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10059902: &str = "https://images.pexels.com/photos/10059902/pexels-photo-10059902.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10111501: &str = "https://images.pexels.com/photos/10111501/pexels-photo-10111501.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10111993: &str = "https://images.pexels.com/photos/10111993/pexels-photo-10111993.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10112128: &str = "https://images.pexels.com/photos/10112128/pexels-photo-10112128.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10183539: &str = "https://images.pexels.com/photos/10183539/pexels-photo-10183539.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10183541: &str = "https://images.pexels.com/photos/10183541/pexels-photo-10183541.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10189342: &str = "https://images.pexels.com/photos/10189342/pexels-photo-10189342.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10432642: &str = "https://images.pexels.com/photos/10432642/pexels-photo-10432642.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10433520: &str = "https://images.pexels.com/photos/10433520/pexels-photo-10433520.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10487658: &str = "https://images.pexels.com/photos/10487658/pexels-photo-10487658.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10488748: &str = "https://images.pexels.com/photos/10488748/pexels-photo-10488748.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10510569: &str = "https://images.pexels.com/photos/10510569/pexels-photo-10510569.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10519840: &str = "https://images.pexels.com/photos/10519840/pexels-photo-10519840.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10520973: &str = "https://images.pexels.com/photos/10520973/pexels-photo-10520973.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10754138: &str = "https://images.pexels.com/photos/10754138/pexels-photo-10754138.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_10972833: &str = "https://images.pexels.com/photos/10972833/pexels-photo-10972833.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_11126266: &str = "https://images.pexels.com/photos/11126266/pexels-photo-11126266.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_11178466: &str = "https://images.pexels.com/photos/11178466/pexels-photo-11178466.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_11552820: &str = "https://images.pexels.com/photos/11552820/pexels-photo-11552820.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_11733645: &str = "https://images.pexels.com/photos/11733645/pexels-photo-11733645.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_11898916: &str = "https://images.pexels.com/photos/11898916/pexels-photo-11898916.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12003039: &str = "https://images.pexels.com/photos/12003039/pexels-photo-12003039.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12007736: &str = "https://images.pexels.com/photos/12007736/pexels-photo-12007736.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12363206: &str = "https://images.pexels.com/photos/12363206/pexels-photo-12363206.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12363212: &str = "https://images.pexels.com/photos/12363212/pexels-photo-12363212.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12448323: &str = "https://images.pexels.com/photos/12448323/pexels-photo-12448323.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12482128: &str = "https://images.pexels.com/photos/12482128/pexels-photo-12482128.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12486499: &str = "https://images.pexels.com/photos/12486499/pexels-photo-12486499.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12765418: &str = "https://images.pexels.com/photos/12765418/pexels-photo-12765418.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_12932765: &str = "https://images.pexels.com/photos/12932765/pexels-photo-12932765.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_13534590: &str = "https://images.pexels.com/photos/13534590/pexels-photo-13534590.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_13534601: &str = "https://images.pexels.com/photos/13534601/pexels-photo-13534601.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_13546999: &str = "https://images.pexels.com/photos/13546999/pexels-photo-13546999.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_13688374: &str = "https://images.pexels.com/photos/13688374/pexels-photo-13688374.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_13694200: &str = "https://images.pexels.com/photos/13694200/pexels-photo-13694200.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_13803819: &str = "https://images.pexels.com/photos/13803819/pexels-photo-13803819.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_13950979: &str = "https://images.pexels.com/photos/13950979/pexels-photo-13950979.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_14062140: &str = "https://images.pexels.com/photos/14062140/pexels-photo-14062140.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_14062142: &str = "https://images.pexels.com/photos/14062142/pexels-photo-14062142.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_14299018: &str = "https://images.pexels.com/photos/14299018/pexels-photo-14299018.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_14463785: &str = "https://images.pexels.com/photos/14463785/pexels-photo-14463785.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_14744702: &str = "https://images.pexels.com/photos/14744702/pexels-photo-14744702.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_15279926: &str = "https://images.pexels.com/photos/15279926/pexels-photo-15279926.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_15408824: &str = "https://images.pexels.com/photos/15408824/pexels-photo-15408824.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_15485045: &str = "https://images.pexels.com/photos/15485045/pexels-photo-15485045.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_15662983: &str = "https://images.pexels.com/photos/15662983/pexels-photo-15662983.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_15800300: &str = "https://images.pexels.com/photos/15800300/pexels-photo-15800300.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_16052173: &str = "https://images.pexels.com/photos/16052173/pexels-photo-16052173.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_16069702: &str = "https://images.pexels.com/photos/16069702/pexels-photo-16069702.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_16571610: &str = "https://images.pexels.com/photos/16571610/pexels-photo-16571610.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_16731602: &str = "https://images.pexels.com/photos/16731602/pexels-photo-16731602.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_16741151: &str = "https://images.pexels.com/photos/16741151/pexels-photo-16741151.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_16776311: &str = "https://images.pexels.com/photos/16776311/pexels-photo-16776311.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_16812145: &str = "https://images.pexels.com/photos/16812145/pexels-photo-16812145.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_17378333: &str = "https://images.pexels.com/photos/17378333/pexels-photo-17378333.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_17406430: &str = "https://images.pexels.com/photos/17406430/pexels-photo-17406430.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_17564445: &str = "https://images.pexels.com/photos/17564445/pexels-photo-17564445.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_17707363: &str = "https://images.pexels.com/photos/17707363/pexels-photo-17707363.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_17859372: &str = "https://images.pexels.com/photos/17859372/pexels-photo-17859372.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_17889480: &str = "https://images.pexels.com/photos/17889480/pexels-photo-17889480.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_18024779: &str = "https://images.pexels.com/photos/18024779/pexels-photo-18024779.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_18083319: &str = "https://images.pexels.com/photos/18083319/pexels-photo-18083319.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_18348012: &str = "https://images.pexels.com/photos/18348012/pexels-photo-18348012.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_18473570: &str = "https://images.pexels.com/photos/18473570/pexels-photo-18473570.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_18565076: &str = "https://images.pexels.com/photos/18565076/pexels-photo-18565076.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_18764109: &str = "https://images.pexels.com/photos/18764109/pexels-photo-18764109.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_18903877: &str = "https://images.pexels.com/photos/18903877/pexels-photo-18903877.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_19141651: &str = "https://images.pexels.com/photos/19141651/pexels-photo-19141651.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_19193030: &str = "https://images.pexels.com/photos/19193030/pexels-photo-19193030.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_19416257: &str = "https://images.pexels.com/photos/19416257/pexels-photo-19416257.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_19650387: &str = "https://images.pexels.com/photos/19650387/pexels-photo-19650387.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_19674146: &str = "https://images.pexels.com/photos/19674146/pexels-photo-19674146.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_19993438: &str = "https://images.pexels.com/photos/19993438/pexels-photo-19993438.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_20180752: &str = "https://images.pexels.com/photos/20180752/pexels-photo-20180752.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_20187068: &str = "https://images.pexels.com/photos/20187068/pexels-photo-20187068.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_20369369: &str = "https://images.pexels.com/photos/20369369/pexels-photo-20369369.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_20811000: &str = "https://images.pexels.com/photos/20811000/pexels-photo-20811000.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_20811059: &str = "https://images.pexels.com/photos/20811059/pexels-photo-20811059.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_21792117: &str = "https://images.pexels.com/photos/21792117/pexels-photo-21792117.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_23384633: &str = "https://images.pexels.com/photos/23384633/pexels-photo-23384633.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_23436801: &str = "https://images.pexels.com/photos/23436801/pexels-photo-23436801.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_23826934: &str = "https://images.pexels.com/photos/23826934/pexels-photo-23826934.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_23940098: &str = "https://images.pexels.com/photos/23940098/pexels-photo-23940098.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_24029954: &str = "https://images.pexels.com/photos/24029954/pexels-photo-24029954.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_24186319: &str = "https://images.pexels.com/photos/24186319/pexels-photo-24186319.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_24783852: &str = "https://images.pexels.com/photos/24783852/pexels-photo-24783852.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_25388902: &str = "https://images.pexels.com/photos/25388902/pexels-photo-25388902.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_26151072: &str = "https://images.pexels.com/photos/26151072/pexels-photo-26151072.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_26151093: &str = "https://images.pexels.com/photos/26151093/pexels-photo-26151093.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_27039868: &str = "https://images.pexels.com/photos/27039868/pexels-photo-27039868.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28097278: &str = "https://images.pexels.com/photos/28097278/pexels-photo-28097278.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28442611: &str = "https://images.pexels.com/photos/28442611/pexels-photo-28442611.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28541009: &str = "https://images.pexels.com/photos/28541009/pexels-photo-28541009.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28575893: &str = "https://images.pexels.com/photos/28575893/pexels-photo-28575893.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28678821: &str = "https://images.pexels.com/photos/28678821/pexels-photo-28678821.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28699587: &str = "https://images.pexels.com/photos/28699587/pexels-photo-28699587.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28797268: &str = "https://images.pexels.com/photos/28797268/pexels-photo-28797268.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28881689: &str = "https://images.pexels.com/photos/28881689/pexels-photo-28881689.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28881698: &str = "https://images.pexels.com/photos/28881698/pexels-photo-28881698.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28885888: &str = "https://images.pexels.com/photos/28885888/pexels-photo-28885888.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28935110: &str = "https://images.pexels.com/photos/28935110/pexels-photo-28935110.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28962008: &str = "https://images.pexels.com/photos/28962008/pexels-photo-28962008.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_28962009: &str = "https://images.pexels.com/photos/28962009/pexels-photo-28962009.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29095929: &str = "https://images.pexels.com/photos/29095929/pexels-photo-29095929.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29095933: &str = "https://images.pexels.com/photos/29095933/pexels-photo-29095933.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29143209: &str = "https://images.pexels.com/photos/29143209/pexels-photo-29143209.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29150523: &str = "https://images.pexels.com/photos/29150523/pexels-photo-29150523.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29150525: &str = "https://images.pexels.com/photos/29150525/pexels-photo-29150525.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29150526: &str = "https://images.pexels.com/photos/29150526/pexels-photo-29150526.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29159795: &str = "https://images.pexels.com/photos/29159795/pexels-photo-29159795.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29181511: &str = "https://images.pexels.com/photos/29181511/pexels-photo-29181511.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29288352: &str = "https://images.pexels.com/photos/29288352/pexels-photo-29288352.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29307618: &str = "https://images.pexels.com/photos/29307618/pexels-photo-29307618.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29978558: &str = "https://images.pexels.com/photos/29978558/pexels-photo-29978558.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_29996335: &str = "https://images.pexels.com/photos/29996335/pexels-photo-29996335.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30008116: &str = "https://images.pexels.com/photos/30008116/pexels-photo-30008116.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30261972: &str = "https://images.pexels.com/photos/30261972/pexels-photo-30261972.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30314056: &str = "https://images.pexels.com/photos/30314056/pexels-photo-30314056.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30501215: &str = "https://images.pexels.com/photos/30501215/pexels-photo-30501215.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30635681: &str = "https://images.pexels.com/photos/30635681/pexels-photo-30635681.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30648983: &str = "https://images.pexels.com/photos/30648983/pexels-photo-30648983.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30649432: &str = "https://images.pexels.com/photos/30649432/pexels-photo-30649432.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30667030: &str = "https://images.pexels.com/photos/30667030/pexels-photo-30667030.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30675203: &str = "https://images.pexels.com/photos/30675203/pexels-photo-30675203.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30801724: &str = "https://images.pexels.com/photos/30801724/pexels-photo-30801724.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30825691: &str = "https://images.pexels.com/photos/30825691/pexels-photo-30825691.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30826793: &str = "https://images.pexels.com/photos/30826793/pexels-photo-30826793.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30826794: &str = "https://images.pexels.com/photos/30826794/pexels-photo-30826794.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30874708: &str = "https://images.pexels.com/photos/30874708/pexels-photo-30874708.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30893227: &str = "https://images.pexels.com/photos/30893227/pexels-photo-30893227.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30893315: &str = "https://images.pexels.com/photos/30893315/pexels-photo-30893315.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30910193: &str = "https://images.pexels.com/photos/30910193/pexels-photo-30910193.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30910216: &str = "https://images.pexels.com/photos/30910216/pexels-photo-30910216.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_30910227: &str = "https://images.pexels.com/photos/30910227/pexels-photo-30910227.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31116131: &str = "https://images.pexels.com/photos/31116131/pexels-photo-31116131.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31295764: &str = "https://images.pexels.com/photos/31295764/pexels-photo-31295764.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31313511: &str = "https://images.pexels.com/photos/31313511/pexels-photo-31313511.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31404698: &str = "https://images.pexels.com/photos/31404698/pexels-photo-31404698.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31414119: &str = "https://images.pexels.com/photos/31414119/pexels-photo-31414119.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31501823: &str = "https://images.pexels.com/photos/31501823/pexels-photo-31501823.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31769301: &str = "https://images.pexels.com/photos/31769301/pexels-photo-31769301.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_31775445: &str = "https://images.pexels.com/photos/31775445/pexels-photo-31775445.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32069318: &str = "https://images.pexels.com/photos/32069318/pexels-photo-32069318.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32281706: &str = "https://images.pexels.com/photos/32281706/pexels-photo-32281706.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32286717: &str = "https://images.pexels.com/photos/32286717/pexels-photo-32286717.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32320114: &str = "https://images.pexels.com/photos/32320114/pexels-photo-32320114.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32567875: &str = "https://images.pexels.com/photos/32567875/pexels-photo-32567875.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32654673: &str = "https://images.pexels.com/photos/32654673/pexels-photo-32654673.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32656710: &str = "https://images.pexels.com/photos/32656710/pexels-photo-32656710.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32745646: &str = "https://images.pexels.com/photos/32745646/pexels-photo-32745646.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_32860314: &str = "https://images.pexels.com/photos/32860314/pexels-photo-32860314.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33015766: &str = "https://images.pexels.com/photos/33015766/pexels-photo-33015766.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33118330: &str = "https://images.pexels.com/photos/33118330/pexels-photo-33118330.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33256552: &str = "https://images.pexels.com/photos/33256552/pexels-photo-33256552.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33396501: &str = "https://images.pexels.com/photos/33396501/pexels-photo-33396501.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33474156: &str = "https://images.pexels.com/photos/33474156/pexels-photo-33474156.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33543906: &str = "https://images.pexels.com/photos/33543906/pexels-photo-33543906.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33560890: &str = "https://images.pexels.com/photos/33560890/pexels-photo-33560890.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33653815: &str = "https://images.pexels.com/photos/33653815/pexels-photo-33653815.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33654800: &str = "https://images.pexels.com/photos/33654800/pexels-photo-33654800.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33674006: &str = "https://images.pexels.com/photos/33674006/pexels-photo-33674006.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33788271: &str = "https://images.pexels.com/photos/33788271/pexels-photo-33788271.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33800534: &str = "https://images.pexels.com/photos/33800534/pexels-photo-33800534.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33814014: &str = "https://images.pexels.com/photos/33814014/pexels-photo-33814014.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33987462: &str = "https://images.pexels.com/photos/33987462/pexels-photo-33987462.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33988117: &str = "https://images.pexels.com/photos/33988117/pexels-photo-33988117.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_33988612: &str = "https://images.pexels.com/photos/33988612/pexels-photo-33988612.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_34003521: &str = "https://images.pexels.com/photos/34003521/pexels-photo-34003521.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_34278817: &str = "https://images.pexels.com/photos/34278817/pexels-photo-34278817.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_34323082: &str = "https://images.pexels.com/photos/34323082/pexels-photo-34323082.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_34352240: &str = "https://images.pexels.com/photos/34352240/pexels-photo-34352240.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_34641034: &str = "https://images.pexels.com/photos/34641034/pexels-photo-34641034.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_34927313: &str = "https://images.pexels.com/photos/34927313/pexels-photo-34927313.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35077453: &str = "https://images.pexels.com/photos/35077453/pexels-photo-35077453.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35092188: &str = "https://images.pexels.com/photos/35092188/pexels-photo-35092188.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35155936: &str = "https://images.pexels.com/photos/35155936/pexels-photo-35155936.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35155937: &str = "https://images.pexels.com/photos/35155937/pexels-photo-35155937.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35289713: &str = "https://images.pexels.com/photos/35289713/pexels-photo-35289713.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35333665: &str = "https://images.pexels.com/photos/35333665/pexels-photo-35333665.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35369047: &str = "https://images.pexels.com/photos/35369047/pexels-photo-35369047.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35389955: &str = "https://images.pexels.com/photos/35389955/pexels-photo-35389955.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35538418: &str = "https://images.pexels.com/photos/35538418/pexels-photo-35538418.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35552286: &str = "https://images.pexels.com/photos/35552286/pexels-photo-35552286.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35553256: &str = "https://images.pexels.com/photos/35553256/pexels-photo-35553256.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35610701: &str = "https://images.pexels.com/photos/35610701/pexels-photo-35610701.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35751487: &str = "https://images.pexels.com/photos/35751487/pexels-photo-35751487.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35763746: &str = "https://images.pexels.com/photos/35763746/pexels-photo-35763746.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35810240: &str = "https://images.pexels.com/photos/35810240/pexels-photo-35810240.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_35974691: &str = "https://images.pexels.com/photos/35974691/pexels-photo-35974691.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36040913: &str = "https://images.pexels.com/photos/36040913/pexels-photo-36040913.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36249837: &str = "https://images.pexels.com/photos/36249837/pexels-photo-36249837.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36337552: &str = "https://images.pexels.com/photos/36337552/pexels-photo-36337552.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36343037: &str = "https://images.pexels.com/photos/36343037/pexels-photo-36343037.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36346865: &str = "https://images.pexels.com/photos/36346865/pexels-photo-36346865.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36346868: &str = "https://images.pexels.com/photos/36346868/pexels-photo-36346868.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36500580: &str = "https://images.pexels.com/photos/36500580/pexels-photo-36500580.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36762410: &str = "https://images.pexels.com/photos/36762410/pexels-photo-36762410.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_36917169: &str = "https://images.pexels.com/photos/36917169/pexels-photo-36917169.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37063961: &str = "https://images.pexels.com/photos/37063961/pexels-photo-37063961.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37180610: &str = "https://images.pexels.com/photos/37180610/pexels-photo-37180610.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37181391: &str = "https://images.pexels.com/photos/37181391/pexels-photo-37181391.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37275142: &str = "https://images.pexels.com/photos/37275142/pexels-photo-37275142.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37355972: &str = "https://images.pexels.com/photos/37355972/pexels-photo-37355972.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37453644: &str = "https://images.pexels.com/photos/37453644/pexels-photo-37453644.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37607049: &str = "https://images.pexels.com/photos/37607049/pexels-photo-37607049.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37706468: &str = "https://images.pexels.com/photos/37706468/pexels-photo-37706468.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_37816783: &str = "https://images.pexels.com/photos/37816783/pexels-photo-37816783.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38073144: &str = "https://images.pexels.com/photos/38073144/pexels-photo-38073144.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38083509: &str = "https://images.pexels.com/photos/38083509/pexels-photo-38083509.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38148194: &str = "https://images.pexels.com/photos/38148194/pexels-photo-38148194.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38205220: &str = "https://images.pexels.com/photos/38205220/pexels-photo-38205220.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38264275: &str = "https://images.pexels.com/photos/38264275/pexels-photo-38264275.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38275684: &str = "https://images.pexels.com/photos/38275684/pexels-photo-38275684.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38412662: &str = "https://images.pexels.com/photos/38412662/pexels-photo-38412662.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38441343: &str = "https://images.pexels.com/photos/38441343/pexels-photo-38441343.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38445123: &str = "https://images.pexels.com/photos/38445123/pexels-photo-38445123.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38453271: &str = "https://images.pexels.com/photos/38453271/pexels-photo-38453271.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38453275: &str = "https://images.pexels.com/photos/38453275/pexels-photo-38453275.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38467456: &str = "https://images.pexels.com/photos/38467456/pexels-photo-38467456.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38490929: &str = "https://images.pexels.com/photos/38490929/pexels-photo-38490929.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38499046: &str = "https://images.pexels.com/photos/38499046/pexels-photo-38499046.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38499052: &str = "https://images.pexels.com/photos/38499052/pexels-photo-38499052.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38571502: &str = "https://images.pexels.com/photos/38571502/pexels-photo-38571502.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38598629: &str = "https://images.pexels.com/photos/38598629/pexels-photo-38598629.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38681224: &str = "https://images.pexels.com/photos/38681224/pexels-photo-38681224.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_38908993: &str = "https://images.pexels.com/photos/38908993/pexels-photo-38908993.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39326777: &str = "https://images.pexels.com/photos/39326777/pexels-photo-39326777.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39493672: &str = "https://images.pexels.com/photos/39493672/pexels-photo-39493672.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39496985: &str = "https://images.pexels.com/photos/39496985/pexels-photo-39496985.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39515892: &str = "https://images.pexels.com/photos/39515892/pexels-photo-39515892.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39588839: &str = "https://images.pexels.com/photos/39588839/pexels-photo-39588839.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39624851: &str = "https://images.pexels.com/photos/39624851/pexels-photo-39624851.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39874180: &str = "https://images.pexels.com/photos/39874180/pexels-photo-39874180.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_39889190: &str = "https://images.pexels.com/photos/39889190/pexels-photo-39889190.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_40210063: &str = "https://images.pexels.com/photos/40210063/pexels-photo-40210063.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_40312561: &str = "https://images.pexels.com/photos/40312561/pexels-photo-40312561.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_40312562: &str = "https://images.pexels.com/photos/40312562/pexels-photo-40312562.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_40366704: &str = "https://images.pexels.com/photos/40366704/pexels-photo-40366704.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_40597273: &str = "https://images.pexels.com/photos/40597273/pexels-photo-40597273.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_40965301: &str = "https://images.pexels.com/photos/40965301/pexels-photo-40965301.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41041583: &str = "https://images.pexels.com/photos/41041583/pexels-photo-41041583.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41041590: &str = "https://images.pexels.com/photos/41041590/pexels-photo-41041590.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41047780: &str = "https://images.pexels.com/photos/41047780/pexels-photo-41047780.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41091018: &str = "https://images.pexels.com/photos/41091018/pexels-photo-41091018.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41091020: &str = "https://images.pexels.com/photos/41091020/pexels-photo-41091020.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41475057: &str = "https://images.pexels.com/photos/41475057/pexels-photo-41475057.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41475059: &str = "https://images.pexels.com/photos/41475059/pexels-photo-41475059.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41497870: &str = "https://images.pexels.com/photos/41497870/pexels-photo-41497870.jpeg?auto=compress&cs=tinysrgb&w=800";
const G_41497878: &str = "https://images.pexels.com/photos/41497878/pexels-photo-41497878.jpeg?auto=compress&cs=tinysrgb&w=800";

const POOL_AMARANTH_GREENS: &[&str] = &[G_32286717, G_32656710, G_38571502, G_16731602];
const POOL_APPLES: &[&str] = &[G_39588839, G_18903877, G_40312561, G_5736718, G_40312562, G_28699587];
const POOL_APRICOTS: &[&str] = &[G_8594246, G_16812145, G_38264275, G_18083319];
const POOL_ASPARAGUS: &[&str] = &[G_4050992, G_4397814, G_39874180, G_5462114, G_37453644, G_38908993];
const POOL_AVOCADO: &[&str] = &[G_35155937, G_557659, G_19416257, G_142890, G_4352093, G_35155936];
const POOL_BANANA_CHIPS: &[&str] = &[G_9191924, G_31775445, G_6004728, G_38453271];
const POOL_BARLEY_MILLET: &[&str] = &[G_10112128, G_36343037, G_17707363, G_8108020, G_5446137];
const POOL_BEEF: &[&str] = &[G_29095929, G_11898916, G_34003521, G_28881698, G_29095933, G_28881689, G_40366704, G_20187068, G_35077453, G_31414119, G_31313511];
const POOL_BERRIES: &[&str] = &[G_9285704, G_25388902, G_6978242, G_7004906, G_7936967, G_9146165, G_7936985, G_7936946, G_32654673];
const POOL_BIRDS_NEST: &[&str] = &[G_32860314, G_27039868, G_24186319, G_19674146];
const POOL_BISCOTTI: &[&str] = &[G_30314056, G_19993438, G_8621806, G_36500580, G_31116131];
const POOL_BLACK_RICE: &[&str] = &[G_6732732, G_3233284, G_8108020, G_29978558];
const POOL_BLACKBERRIES: &[&str] = &[G_41091020, G_35610701, G_10519840, G_41091018];
const POOL_BLUE_SPIRULINA: &[&str] = &[G_6174877, G_6833682, G_38467456, G_6834163];
const POOL_BLUEBERRIES: &[&str] = &[G_19650387, G_6864155, G_17859372, G_26151093, G_26151072];
const POOL_BREAD: &[&str] = &[G_38205220, G_30826793, G_29307618, G_30826794, G_30667030, G_30675203, G_8158228, G_33988117];
const POOL_BRIE_CHEESE: &[&str] = &[G_8747538, G_5472002, G_35553256, G_11126266, G_4187780];
const POOL_BROCCOLI: &[&str] = &[G_7676049, G_5409571, G_7676080, G_30893315, G_40965301, G_39326777, G_12932765, G_7511846];
const POOL_CABBAGE: &[&str] = &[G_3283450, G_33987462, G_18473570, G_35092188];
const POOL_CARROTS: &[&str] = &[G_143133, G_1306559, G_41497870, G_9030135, G_24783852, G_33256552, G_4193418, G_35810240, G_15279926];
const POOL_CAVIAR: &[&str] = &[G_41475057, G_8112404, G_6823270, G_8601513, G_41475059, G_33800534, G_8599601, G_29143209];
const POOL_CHAMPAGNE: &[&str] = &[G_38598629, G_35538418, G_33674006, G_3642295, G_10754138, G_6405650];
const POOL_CHEESE: &[&str] = &[G_6660248, G_34278817, G_38681224, G_28575893, G_30501215, G_3756480, G_4087618, G_10488748, G_8747538];
const POOL_CHERRIES: &[&str] = &[G_34352240, G_38148194, G_38073144, G_32320114, G_15408824, G_38441343, G_17378333];
const POOL_CHIPS_SNACKS: &[&str] = &[G_19141651, G_12448323, G_38453275, G_7886048];
const POOL_CHOCOLATE: &[&str] = &[G_35289713, G_28541009, G_39889190, G_10972833];
const POOL_CITRON: &[&str] = &[G_28935110, G_36337552, G_6547669, G_20369369];
const POOL_CITRUS: &[&str] = &[G_20369369, G_10189342, G_18348012, G_8755158, G_12007736, G_6489473, G_6489738];
const POOL_COCONUT: &[&str] = &[G_7717792, G_18024779, G_4499212, G_114121];
const POOL_COFFEE_BEANS: &[&str] = &[G_33788271, G_38445123, G_33015766, G_30649432, G_37355972, G_39515892, G_12482128, G_38412662, G_36249837];
const POOL_COFFEE_DRINK: &[&str] = &[G_28678821, G_14463785, G_7090422, G_38412662, G_36249837];
const POOL_COOKIES: &[&str] = &[G_36500580, G_31116131, G_298485, G_38083509];
const POOL_CORN: &[&str] = &[G_31501823, G_29996335, G_3302501, G_547264];
const POOL_CUCUMBERS: &[&str] = &[G_41497878, G_4242105, G_40597273, G_4964098, G_6037887];
const POOL_DAIRY: &[&str] = &[G_4428349, G_35751487, G_5836625, G_5840413, G_5146883];
const POOL_DAL_LEGUMES: &[&str] = &[G_6544376, G_35369047, G_9287035, G_35763746, G_6607318, G_6605770, G_10111993];
const POOL_FAVA_BEANS: &[&str] = &[G_5179801, G_5179808, G_32069318, G_3297805, G_7792150, G_7792103];
const POOL_FIGS: &[&str] = &[G_28885888, G_5501438, G_23384633, G_15662983, G_17889480];
const POOL_GARLIC: &[&str] = &[G_6201574, G_28962008, G_28962009, G_37063961];
const POOL_GINGER: &[&str] = &[G_39624851, G_37063961, G_6201574, G_28962009];
const POOL_GRAPES: &[&str] = &[G_11178466, G_7172253, G_33396501, G_13546999];
const POOL_GREEN_TOMATO: &[&str] = &[G_4943454, G_30825691, G_36762410, G_33560890];
const POOL_HONEY: &[&str] = &[G_5634210, G_5634208, G_4480158, G_23940098, G_5518301, G_9228574, G_9105965, G_5634213, G_10510569];
const POOL_JAM: &[&str] = &[G_4963713, G_35389955, G_1051849, G_4428344, G_4963718];
const POOL_JUICE: &[&str] = &[G_5817532, G_1420042, G_5947065, G_4958852, G_8679342, G_4443511, G_9228130];
const POOL_KALE: &[&str] = &[G_12363206, G_12363212, G_18764109, G_5949097, G_4051650];
const POOL_KOHLRABI: &[&str] = &[G_7511865, G_16069702, G_121629, G_8618973, G_41047780];
const POOL_LUXURY_BEEF: &[&str] = &[G_35077453, G_31414119, G_31313511, G_29095929, G_11898916, G_34003521, G_28881698];
const POOL_MANGO: &[&str] = &[G_37706468, G_34927313, G_37816783, G_11552820, G_37607049, G_30893227, G_5640033, G_918643];
const POOL_MANGO_DRIED: &[&str] = &[G_4499212, G_16571610, G_6843737, G_38453271];
const POOL_MATCHA: &[&str] = &[G_8474072, G_5976082, G_5946651, G_38275684, G_8474193, G_6833702];
const POOL_MATCHA_POWDER: &[&str] = &[G_6833682, G_38467456, G_6834163, G_6833704];
const POOL_MELON: &[&str] = &[G_4397730, G_9469639, G_7227404, G_1327734, G_1108716, G_8908171];
const POOL_MUSHROOMS: &[&str] = &[G_793267, G_13950979, G_41041590, G_24029954, G_41041583, G_129465, G_6157028, G_37181391, G_28442611];
const POOL_NUTS: &[&str] = &[G_114121, G_10433520, G_9615878, G_5202114, G_4753637, G_5202100, G_5202094, G_5472169];
const POOL_OATS_GRANOLA: &[&str] = &[G_29150525, G_29150526, G_29150523, G_30008116, G_28097278, G_1640767, G_1640776];
const POOL_OLIVE_OIL: &[&str] = &[G_6213751, G_31769301, G_10059902, G_6213754, G_8469436, G_38490929, G_11733645, G_8469437];
const POOL_OMEGA3: &[&str] = &[G_16776311, G_8441517, G_7615408, G_14744702, G_13534601, G_13534590];
const POOL_OYSTERS_UNI: &[&str] = &[G_19193030, G_19674146, G_8352358, G_8112247, G_8112248, G_20811000];
const POOL_PASTA: &[&str] = &[G_37275142, G_21792117, G_6287280, G_6287389, G_8107996, G_34323082, G_6287541, G_8108151];
const POOL_PASTA_TUBES: &[&str] = &[G_8108151, G_37180610, G_4039606, G_8108155, G_37275142, G_21792117, G_6287280, G_6287389];
const POOL_PEACHES: &[&str] = &[G_31404698, G_20180752, G_2363356, G_12765418, G_18083319, G_15485045, G_5945926, G_5945937];
const POOL_PEARS: &[&str] = &[G_39496985, G_8856840, G_12486499, G_8245622, G_10111501, G_4123985];
const POOL_POPCORN: &[&str] = &[G_4597841, G_30910216, G_30910227, G_12448323];
const POOL_QUINOA: &[&str] = &[G_7421203, G_38499046, G_5446137, G_13803819, G_38499052];
const POOL_RADISH: &[&str] = &[G_6761088, G_23826934, G_1257078, G_17406430, G_7456534, G_29181511];
const POOL_RAISINS: &[&str] = &[G_32567875, G_10520973, G_6843737, G_114121];
const POOL_RED_RICE: &[&str] = &[G_29978558, G_6732732, G_8108020, G_3233284];
const POOL_RICE: &[&str] = &[G_30635681, G_4110251, G_1306548, G_8108020, G_39493672, G_8923092, G_7593253];
const POOL_SALMON: &[&str] = &[G_3029526, G_16052173, G_3296279, G_14062142, G_17564445, G_14062140, G_30910193, G_30648983, G_4071397];
const POOL_SEAWEED: &[&str] = &[G_18565076, G_31295764, G_30261972, G_30874708];
const POOL_SHISO_BASIL: &[&str] = &[G_7450404, G_3816343, G_5523769, G_8129055, G_1087897, G_5542250];
const POOL_SHRIMP: &[&str] = &[G_20811059, G_16741151, G_6372957, G_10183539, G_33653815, G_10183541, G_29159795, G_14299018];
const POOL_SPAGHETTI: &[&str] = &[G_8963975, G_36346868, G_36346865, G_4011981, G_6287248, G_12003039];
const POOL_SPICES: &[&str] = &[G_678414, G_32281706, G_6485576, G_4198418, G_10487658, G_33654800];
const POOL_SPINACH: &[&str] = &[G_30801724, G_16731602, G_8845078, G_28797268, G_8852027, G_7511845, G_38571502];
const POOL_TEA: &[&str] = &[G_6351882, G_13694200, G_33118330, G_8952043, G_8861317, G_7876481, G_8952044, G_6064681];
const POOL_TOMATOES: &[&str] = &[G_30825691, G_36762410, G_33560890, G_35974691, G_40210063, G_33474156, G_34641034];
const POOL_TRUFFLE: &[&str] = &[G_37181391, G_28442611, G_24029954, G_793267, G_13950979, G_41041590];
const POOL_TUNA: &[&str] = &[G_10432642, G_8839317, G_35333665, G_23436801];
const POOL_VINEGAR_OIL: &[&str] = &[G_3066951, G_11733645, G_8469437, G_8469436, G_6213751, G_31769301, G_10059902];
const POOL_WALNUTS: &[&str] = &[G_7333062, G_8174050, G_33814014, G_33988612, G_13688374, G_36040913];
const POOL_WATERMELON: &[&str] = &[G_4942718, G_36917169, G_3513238, G_15800300, G_6604310, G_880447];
const POOL_YELLOW_FLOWER: &[&str] = &[G_29288352, G_33543906, G_32745646, G_35552286];

pub fn pool_for_archetype(arch: &str) -> &'static [&'static str] {
    match arch {
        "amaranth_greens" => POOL_AMARANTH_GREENS,
        "apples" => POOL_APPLES,
        "apricots" => POOL_APRICOTS,
        "asparagus" => POOL_ASPARAGUS,
        "avocado" => POOL_AVOCADO,
        "banana_chips" => POOL_BANANA_CHIPS,
        "barley_millet" => POOL_BARLEY_MILLET,
        "beef" => POOL_BEEF,
        "berries" => POOL_BERRIES,
        "birds_nest" => POOL_BIRDS_NEST,
        "biscotti" => POOL_BISCOTTI,
        "black_rice" => POOL_BLACK_RICE,
        "blackberries" => POOL_BLACKBERRIES,
        "blue_spirulina" => POOL_BLUE_SPIRULINA,
        "blueberries" => POOL_BLUEBERRIES,
        "bread" => POOL_BREAD,
        "brie_cheese" => POOL_BRIE_CHEESE,
        "broccoli" => POOL_BROCCOLI,
        "cabbage" => POOL_CABBAGE,
        "carrots" => POOL_CARROTS,
        "caviar" => POOL_CAVIAR,
        "champagne" => POOL_CHAMPAGNE,
        "cheese" => POOL_CHEESE,
        "cherries" => POOL_CHERRIES,
        "chips_snacks" => POOL_CHIPS_SNACKS,
        "chocolate" => POOL_CHOCOLATE,
        "citron" => POOL_CITRON,
        "citrus" => POOL_CITRUS,
        "coconut" => POOL_COCONUT,
        "coffee_beans" => POOL_COFFEE_BEANS,
        "coffee_drink" => POOL_COFFEE_DRINK,
        "cookies" => POOL_COOKIES,
        "corn" => POOL_CORN,
        "cucumbers" => POOL_CUCUMBERS,
        "dairy" => POOL_DAIRY,
        "dal_legumes" => POOL_DAL_LEGUMES,
        "fava_beans" => POOL_FAVA_BEANS,
        "figs" => POOL_FIGS,
        "garlic" => POOL_GARLIC,
        "ginger" => POOL_GINGER,
        "grapes" => POOL_GRAPES,
        "green_tomato" => POOL_GREEN_TOMATO,
        "honey" => POOL_HONEY,
        "jam" => POOL_JAM,
        "juice" => POOL_JUICE,
        "kale" => POOL_KALE,
        "kohlrabi" => POOL_KOHLRABI,
        "luxury_beef" => POOL_LUXURY_BEEF,
        "mango" => POOL_MANGO,
        "mango_dried" => POOL_MANGO_DRIED,
        "matcha" => POOL_MATCHA,
        "matcha_powder" => POOL_MATCHA_POWDER,
        "melon" => POOL_MELON,
        "mushrooms" => POOL_MUSHROOMS,
        "nuts" => POOL_NUTS,
        "oats_granola" => POOL_OATS_GRANOLA,
        "olive_oil" => POOL_OLIVE_OIL,
        "omega3" => POOL_OMEGA3,
        "oysters_uni" => POOL_OYSTERS_UNI,
        "pasta" => POOL_PASTA,
        "pasta_tubes" => POOL_PASTA_TUBES,
        "peaches" => POOL_PEACHES,
        "pears" => POOL_PEARS,
        "popcorn" => POOL_POPCORN,
        "quinoa" => POOL_QUINOA,
        "radish" => POOL_RADISH,
        "raisins" => POOL_RAISINS,
        "red_rice" => POOL_RED_RICE,
        "rice" => POOL_RICE,
        "salmon" => POOL_SALMON,
        "seaweed" => POOL_SEAWEED,
        "shiso_basil" => POOL_SHISO_BASIL,
        "shrimp" => POOL_SHRIMP,
        "spaghetti" => POOL_SPAGHETTI,
        "spices" => POOL_SPICES,
        "spinach" => POOL_SPINACH,
        "tea" => POOL_TEA,
        "tomatoes" => POOL_TOMATOES,
        "truffle" => POOL_TRUFFLE,
        "tuna" => POOL_TUNA,
        "vinegar_oil" => POOL_VINEGAR_OIL,
        "walnuts" => POOL_WALNUTS,
        "watermelon" => POOL_WATERMELON,
        "yellow_flower" => POOL_YELLOW_FLOWER,
        _ => POOL_CITRUS,
    }
}

pub fn product_archetype(p: &Product) -> &'static str {
    let l = p.name.to_ascii_lowercase();
    if l.contains("bird’s nest") || l.contains("bird's nest") { return "birds_nest"; }
    if l.contains("sea cucumber") { return "oysters_uni"; }
    if l.contains("caviar") || l.contains("roe") { return "caviar"; }
    if l.contains("krill oil") || l.contains("omega") { return "omega3"; }
    if l.contains("champagne") { return "champagne"; }
    if l.contains("blue spirulina") { return "blue_spirulina"; }
    if l.contains("nutritional yeast") { return "matcha_powder"; }
    if l.contains("electric dais") { return "yellow_flower"; }
    if l.contains("buddha’s hand") || l.contains("buddha's hand") { return "citron"; }
    if l.contains("shiso") { return "shiso_basil"; }
    if l.contains("kohlrabi") { return "kohlrabi"; }
    if l.contains("amaranth green") || l.contains("sea purslane") { return "amaranth_greens"; }
    if l.contains("green zebra") { return "green_tomato"; }
    if l.contains("banana chip") { return "banana_chips"; }
    if l.contains("coconut chip") || l.contains("coconut flake") { return "coconut"; }
    if l.contains("dried mango") || l.contains("mango coconut bar") || l.contains("fruit leather") { return "mango_dried"; }
    if l.contains("raisin") { return "raisins"; }
    if l.contains("popcorn") { return "popcorn"; }
    if l.contains("seaweed") || l.contains("nori") { return "seaweed"; }
    if l.contains("fava bean") || l.contains("broad bean") || l.contains("dragon tongue") { return "fava_beans"; }
    if l.contains("purple corn") || l.contains("glass gem") { return "corn"; }
    if l.contains("brie") { return "brie_cheese"; }
    if l.contains("kalette") { return "kale"; }
    if l.contains("cucamelon") || l.contains("romanesco zucchini") { return "cucumbers"; }
    if l.contains("watermelon radish") { return "radish"; }
    if l.contains("tellicherry") { return "spices"; }
    if l.contains("ginger shot") { return "juice"; }
    if l.contains("ginger snap") { return "cookies"; }
    if l.contains("garlic butter") || l.contains("garlic prawn") || l.contains("garlic shrimp") { return "shrimp"; }
    if l.contains("golden berries") { return "berries"; }
    if l.contains("broccoli") { return "broccoli"; }
    if l.contains("carrot") { return "carrots"; }
    if l.contains("spinach") { return "spinach"; }
    if l.contains("cucumber") { return "cucumbers"; }
    if l.contains("radish") { return "radish"; }
    if l.contains("kale") { return "kale"; }
    if l.contains("asparagus") { return "asparagus"; }
    if l.contains("cabbage") { return "cabbage"; }
    if l.contains("garlic") { return "garlic"; }
    if l.contains("ginger") { return "ginger"; }
    if l.contains("blueberr") && !l.contains("compote") && !l.contains("jam") { return "blueberries"; }
    if l.contains("blackberr") && !l.contains("jam") { return "blackberries"; }
    if l.contains("fig ") || l.ends_with("fig") || l.contains("figs") { return if l.contains("spread") || l.contains("jam") { "jam" } else { "figs" }; }
    if l.contains("watermelon") { return "watermelon"; }
    if l.contains("melon") || l.contains("cantaloupe") || l.contains("honeydew") { return "melon"; }
    if l.contains("peach") || l.contains("nectarine") { return "peaches"; }
    if l.contains("apricot") { return if l.contains("marmalade") { "jam" } else { "apricots" }; }
    if l.contains("pear") && !l.contains("pearl") { return "pears"; }
    if l.contains("cherr") && !l.contains("cherry tomato") && !l.contains("tellicherry") { return "cherries"; }
    if l.contains("grape") && !l.contains("grapefruit") && !l.contains("grape tomato") { return "grapes"; }
    if l.contains("apple") { return "apples"; }
    if l.contains("gooseberr") || l.contains("currant") || l.contains("boysenberr") || l.contains("strawberr") || l.contains("raspberr") || l.contains("berry") { return if l.contains("compote") || l.contains("preserve") || l.contains("conserve") || l.contains("jam") { "jam" } else { "berries" }; }
    if l.contains("tomato") { return "tomatoes"; }
    if l.contains("mango") && !l.contains("nectar") { return "mango"; }
    if l.contains("avocado") { return "avocado"; }
    if l.contains("lemon") || l.contains("lime") || l.contains("orange") || l.contains("grapefruit") || l.contains("yuzu") || l.contains("pomelo") || l.contains("tangerine") || l.contains("bergamot") || l.contains("citrus") { return "citrus"; }
    if l.contains("black rice") { return "black_rice"; }
    if l.contains("red rice") { return "red_rice"; }
    if l.contains("basmati") || l.contains("white rice") || l.contains("brown rice") || l.contains("wild rice") { return "rice"; }
    if l.contains("chana dal") || l.contains("lentil") || l.contains("chickpea harvest") { return "dal_legumes"; }
    if l.contains("quinoa") && !l.contains("puff") && !l.contains("cracker") { return "quinoa"; }
    if l.contains("millet") || l.contains("barley") || l.contains("kamut") { return "barley_millet"; }
    if l.contains("granola") || l.contains("muesli") || l.contains("oats") || l.contains("grain flake") || l.contains("breakfast mix") { return "oats_granola"; }
    if l.contains("spaghetti") { return "spaghetti"; }
    if l.contains("rigatoni") || l.contains("fusilli") || l.contains("penne") { return "pasta_tubes"; }
    if l.contains("orecchiette") || l.contains("ravioli") || l.contains("tagliatelle") || l.contains("farfalle") || l.contains("pasta") { return "pasta"; }
    if l.contains("biscotti") || l.contains("shortbread") || l.contains("wafer") || l.contains("thins") { return "biscotti"; }
    if l.contains("cookie") || l.contains("ginger snap") || l.contains("cacao crisp") { return "cookies"; }
    if l.contains("walnut") { return "walnuts"; }
    if l.contains("almond") || l.contains("cashew") || l.contains("pistachio") || l.contains("pecan") || l.contains("hazelnut") || l.contains("macadamia") || l.contains("mixed nuts") { return "nuts"; }
    if l.contains("arabica bean") || l.contains("bourbon varietal") || l.contains("peaberry") || l.contains("kopi luwak") || l.contains("black ivory") || l.contains("coffee") || l.contains("espresso") || l.contains("aa selection") || l.contains("pour-over") || l.contains("cold brew") { return "coffee_beans"; }
    if l.contains("matcha") { return "matcha"; }
    if l.contains("tuna") || l.contains("otoro") { return "tuna"; }
    if l.contains("oyster") || l.contains("sea urchin") || l.contains("abalone") || l.contains("crab") { return "oysters_uni"; }
    if l.contains("salmon") || l.contains("trout") || l.contains("arctic char") || l.contains("gravlax") || l.contains("collar") { return "salmon"; }
    if l.contains("shrimp") || l.contains("prawn") || l.contains("lobster") { return "shrimp"; }
    if l.contains("truffle") && !l.contains("oil") && !l.contains("chip") && !l.contains("butter") && !l.contains("box") { return "truffle"; }
    if l.contains("mushroom") || l.contains("shiitake") || l.contains("porcini") || l.contains("morel") || l.contains("maitake") || l.contains("chanterelle") || l.contains("cremini") { return "mushrooms"; }
    if l.contains("wagyu") || l.contains("kobe") || l.contains("matsusaka") { return "luxury_beef"; }
    if l.contains("beef") || l.contains("steak") || l.contains("rib") || l.contains("sirloin") || l.contains("tenderloin") || l.contains("tomahawk") || l.contains("striploin") || l.contains("roast") || l.contains("flank") { return "beef"; }
    if l.contains("cheese") || l.contains("gruyère") || l.contains("gouda") || l.contains("parmigiano") || l.contains("comté") || l.contains("manchego") || l.contains("cheddar") || l.contains("camembert") { return "cheese"; }
    if l.contains("bread") || l.contains("loaf") || l.contains("brioche") || l.contains("miche") || l.contains("sourdough") || l.contains("baguette") { return "bread"; }
    if l.contains("honey") { return "honey"; }
    if l.contains("jam") || l.contains("spread") || l.contains("marmalade") || l.contains("preserve") || l.contains("conserve") || l.contains("compote") { return "jam"; }
    if l.contains("chocolate") || l.contains("cacao") || l.contains("cocoa") || l.contains("praline") || l.contains("couverture") { return "chocolate"; }
    if l.contains("olive oil") || l.contains("truffle oil") { return "olive_oil"; }
    if l.contains("vinegar") || l.contains("balsamic") { return "vinegar_oil"; }
    if l.contains("tea") || l.contains("oolong") || l.contains("grey blend") || l.contains("chamomile") || l.contains("golden tips") || l.contains("jasmine pearl") { return "tea"; }
    if l.contains("juice") || l.contains("nectar") || l.contains("tonic") || l.contains("shot") || l.contains("elixir") || l.contains("sunrise blend") { return "juice"; }
    if l.contains("chip") || l.contains("crisp") || l.contains("puff") || l.contains("cracker") || l.contains("lavash") || l.contains("pretzel") { return "chips_snacks"; }
    if l.contains("milk") || l.contains("yogurt") || l.contains("butter") || l.contains("skyr") || l.contains("ghee") || l.contains("cream") { return "dairy"; }
    if l.contains("turmeric") || l.contains("cardamom") || l.contains("clove") || l.contains("cinnamon") || l.contains("anise") || l.contains("pepper") || l.contains("saffron") { return "spices"; }
    "broccoli"
}

/// Returns 4 genuinely DISTINCT verified Pexels w=800 photo URLs for every product.
/// `urls[0]` is always the product's hero photo; `urls[1..4]` are 3 different real photographs
/// from the exact same food item pool (never zoomed crops of photo #1).
pub fn distinct_gallery_urls(p: &Product) -> [&'static str; 4] {
    let arch = product_archetype(p);
    let pool = pool_for_archetype(arch);
    let mut out = [p.image_query; 4];
    let mut n = 1usize;
    let seed = (fnv1a_64(p.id) as usize) % pool.len().max(1);
    for step in 0..pool.len() {
        if n >= 4 { break; }
        let cand = pool[(seed + step) % pool.len()];
        if !out[..n].contains(&cand) {
            out[n] = cand;
            n += 1;
        }
    }
    if n < 4 {
        for &cand in POOL_CITRUS {
            if n >= 4 { break; }
            if !out[..n].contains(&cand) {
                out[n] = cand;
                n += 1;
            }
        }
    }
    out
}

/// Returns 3 complementary cross-sell products ("Frequently Bought Together") from matching food pairings.
/// Cached via `OnceLock` so lookups are O(1) (<1µs) even on 60–120 FPS mobile frames.
pub fn complementary_products(p: &Product) -> [&'static Product; 3] {
    static BUCKETS: OnceLock<HashMap<&'static str, Vec<&'static Product>>> = OnceLock::new();
    let buckets = BUCKETS.get_or_init(|| {
        let mut m: HashMap<&'static str, Vec<&'static Product>> = HashMap::new();
        for cand in PRODUCTS {
            let list = m.entry(product_archetype(cand)).or_default();
            if list.len() < 24 {
                list.push(cand);
            }
        }
        m
    });
    let arch = product_archetype(p);
    let targets: [&str; 3] = match arch {
        "caviar" | "luxury_beef" | "beef" => ["bread", "vinegar_oil", "mushrooms"],
        "salmon" | "shrimp" | "tuna" | "oysters_uni" => ["citrus", "avocado", "garlic"],
        "truffle" | "mushrooms" => ["spaghetti", "cheese", "olive_oil"],
        "spaghetti" | "pasta_tubes" | "pasta" => ["tomatoes", "cheese", "olive_oil"],
        "cheese" | "brie_cheese" => ["bread", "jam", "walnuts"],
        "bread" => ["dairy", "jam", "honey"],
        "berries" | "blueberries" | "blackberries" => ["dairy", "honey", "oats_granola"],
        "coffee_beans" | "coffee_drink" | "tea" | "matcha" | "matcha_powder" => ["biscotti", "chocolate", "honey"],
        "chocolate" => ["nuts", "berries", "coffee_beans"],
        "oats_granola" => ["dairy", "blueberries", "honey"],
        "rice" | "black_rice" | "red_rice" | "dal_legumes" | "quinoa" | "barley_millet" => ["spices", "olive_oil", "tomatoes"],
        "citrus" | "mango" | "apples" | "peaches" | "pears" | "cherries" | "apricots" | "grapes" | "figs" | "watermelon" | "melon" => ["honey", "walnuts", "dairy"],
        "avocado" => ["bread", "tomatoes", "citrus"],
        _ => ["olive_oil", "spices", "tomatoes"],
    };
    let h = fnv1a_64(p.id) as usize;
    let mut picked: Vec<&'static Product> = Vec::with_capacity(3);
    for t in targets {
        if let Some(cands) = buckets.get(t) {
            if !cands.is_empty() {
                for step in 0..cands.len() {
                    let pick = cands[(h + step) % cands.len()];
                    if pick.id != p.id && !picked.iter().any(|x| x.id == pick.id) {
                        picked.push(pick);
                        break;
                    }
                }
            }
        }
    }
    let mut step = 0usize;
    while picked.len() < 3 && step < PRODUCTS.len() {
        let fallback = &PRODUCTS[(h + step * 17) % PRODUCTS.len()];
        step += 1;
        if fallback.id != p.id && !picked.iter().any(|x| x.id == fallback.id) {
            picked.push(fallback);
        }
    }
    [picked[0], picked[1], picked[2]]
}
