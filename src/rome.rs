use daemon::Daemon;
use name::Name::Caesar;
use name::Name::Cicero;
use name::Name::Remus;
use name::Name::Romulus;

use bible::genealogy::יֵשׁוּ;

pub const JUPITER: &Daemon = &Daemon {
    names: &[name::Name::Jupiter],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const JUNO: &Daemon = &Daemon {
    names: &[name::Name::Juno],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const MARS: &Daemon = &Daemon {
    names: &[name::Name::Mars],
    words: daemon::NONE,
    deeds: &[],

    father: Some(JUPITER),
    mother: Some(JUNO),
    teacher: None,

    predecessor: None,
};

// 753 - 716
pub const ROMULUS: &Daemon = &Daemon {
    names: &[Romulus],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MARS),
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const REMUS: &Daemon = &Daemon {
    names: &[Remus],
    words: daemon::NONE,
    deeds: &[],

    father: Some(MARS),
    mother: None,
    teacher: None,

    predecessor: None,
};

pub const CICERO: &Daemon = &Daemon {
    names: &[Cicero],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

// 715 - 672
pub const NUMA_POMPILIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ROMULUS),
};

// 672 - 640
pub const TULLUS_HOSTILIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(NUMA_POMPILIUS),
};

// 640 - 616
pub const ANCUS_MARCIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(TULLUS_HOSTILIUS),
};

// 616 - 578
pub const TARQUINIUS_PRISCUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ANCUS_MARCIUS),
};

// 578 - 534
pub const SERVIUS_TULLIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(TARQUINIUS_PRISCUS),
};

// 534 -509
pub const TARQUINIUS_SUPERBUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(SERVIUS_TULLIUS),
};

pub const CAESAR: &Daemon = &Daemon {
    names: &[Caesar],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: None,
};

// // Julio-Claudian dynasty
// Causar Augustus, "Augustus"; 16 January 27 BC - 19 August AD 14
pub const AUGUSTUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(CAESAR),
};

// Tiberius Caesar Augustus, "Tiberius"; 17 September 14 - 16 March 37
pub const TIBERIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(AUGUSTUS),
};

// Gaius Caesar Augustus Germanicus, "Caligula"; 18 March 37 - 24 January 41
pub const CALIGULA: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(TIBERIUS),
};

// Tiberius Claudius Caesar Augustus Germanicus, "Claudius"; 24 January 31 - 13 October 54
pub const CLAUDIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(CALIGULA),
};

// Nero Claudius Caesar Augustus Germanicus, "Nero"; 13 October 54 - 9 June 68
pub const NERO: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(CLAUDIUS),
};

// // Year of the Four Emperors
// Servius Galba Caesar Augustus, "Galba"; 8 June 68 - 15 January 69
pub const GALBA: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(NERO),
};

// Marcus Otho Caesar Augustus, "Otho", 15 January - 16 April 69
pub const OTHO: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(GALBA),
};

// Aulus Vitellius Germanicus Augustus, "Vitellius"; 19 April - 20 December 69
pub const VITELLIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(OTHO),
};

// // Flavian dynasty
// Caesar Vespasianus Augustus, "Vespasian"; 1 July 69 - 23 June 79
pub const VESPASIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(VITELLIUS),
};

// Caesar Domitianus Augustus, "Domitian"; 14 September 81 - 18 September 96
pub const DOMITIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(VESPASIAN),
};

// // Nerva-Antonine dynasty
// Nerva Caesar Augustus, "Nerva"; 18 September 96 - 27 January 98
pub const NERVA: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(DOMITIAN),
};

// Caesar Nerva Traianus Augustus, "Trajan"; 28 January 98 - 9 August (?) 117
pub const TRAJAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(NERVA),
};

// Caesar Traianus Hadrianus Augustus, "Hadrian"; 11 August 117 - 10 July 138
pub const HADRIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(TRAJAN),
};

// Titus Aelius Hadrianus Antoninus Pius, "Antoninus Pius"; 10 July 138 - 7 March 161
pub const ANTONINUS_PIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(HADRIAN),
};

// Marcus Aurelius Antoninus, "Marcus Aurelius"; 7 March 161 - 17 March 180
pub const MARCUS_AURELIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ANTONINUS_PIUS),
};

// Lucius Aurelius Verus, "Lucius Verus"; 7 March 161 - January/February 169
pub const LUCIUS_VERUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors?
    predecessor: Some(MARCUS_AURELIUS),
};

// Marcus Aurelius Commodus Antoninus / Lucius Aelius Aurelius Commodus, "Commodus"; 17 March 180 - 31 December 192
pub const COMMODUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(MARCUS_AURELIUS),
};

// // Year of the Five Emperors
// Publius Helvius Pertinax, "Pertinax"; 1 January - 28 March 193
pub const PERTINAX: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(COMMODUS),
};

// Marcus Didius Severus Julianus, "Didius Julianus"; 28 March - 1 June 193
pub const DIDIUS_JULIANUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(PERTINAX),
};

// // Severan dynasty
// Lucius Septimius Severus Pertinax, "Septimius Severus"; 9 April 193 - 4 February 211
pub const SEPTIMIUS_SEVERUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(DIDIUS_JULIANUS),
};

// Publius Septimius Geta, "Geta"; 4 February 211 - 26 December 211
pub const GETA: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(SEPTIMIUS_SEVERUS),
};

// Marcus Aurelius Antoninus, "Caracalla"; 4 February 211 - 8 April 217
pub const CARACALLA: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(GETA),
};

// Marcus Opelius Severus Macrinus, "Macrinus"; 11 April 217 - 8 June 218
pub const MACRINUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(CARACALLA),
};

// Marcus Opelius Antoninus Diadumenianus, "Diadumenian"; Late May - June 218
pub const DIADUMENIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(MACRINUS),
};

// Marcus Aurelius Antoninus, "Elegabalus"; 16 May 218 - 13 March 222
pub const ELEGABALUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(DIADUMENIAN),
};

// Marcus Aurelius Severus Alexander, "Severus Alexander"; 14 March 222 - March 235
pub const SEVERUS_ALEXANDER: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ELEGABALUS),
};

// // Crisis of the Third Century
// Gaius Julius Verus Maximinus, "Maximinus I (Thrax)"; March 235 - June 238
pub const MAXIMUS_I_THRAX: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(SEVERUS_ALEXANDER),
};

// Marcus Antonius Gordianus Sempronianus Romanus, "Gordian I"; April - May 238
pub const GORDIAN_I: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(MAXIMUS_I_THRAX),
};

// Marcus Antonius Gordianus Sempronianus Romanus, "Gordian II"; April - May 238
pub const GORDIAN_II: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(MAXIMUS_I_THRAX),
};

// Marcus Clodius Pupienus Maximus, "Pupienus"; May - August 238
pub const PUPIENUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(GORDIAN_I),
};

// Decimus Caelius Calvinus Balbinus, "Balbinus"; May - August 238
pub const BALBINUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(GORDIAN_I),
};

// Marcus Antonius Gordianus, "Gordian III"; August 238 - February 244
pub const GORDIAN_III: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(BALBINUS),
};

// Marcus Julius Philippus, "Philip I (the Arab)"; February 244 - September/October 249
pub const PHILIP_I_THE_ARAB: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(GORDIAN_III),
};

// Marcus Julius Severus Philippus, "Philip II (the Younger)"; July/August 247 - September/October 249
pub const PHILIP_II_THE_YOUNGER: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(GORDIAN_III),
};

// Gaius Messius Quintus Traianus Decius, "Decius"; September/October 249 - June 251
pub const DECIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(PHILIP_I_THE_ARAB),
};

// Quintus Herennius Etruscus Messius Decius, "Herennius Etruscus"; May/June - June 251
pub const HERENNIUS_ETRUSCUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(PHILIP_I_THE_ARAB),
};

// Gaius Vibius Trebonianus Gallus, "Trebonianus Gallus"; June 251 - August 253
pub const TREBONIANUS_GALLUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(DECIUS),
};

// Gaius Valens Hostilianus Messius Quintus, "Hostilian"; June - July 251
pub const HOSTILIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(DECIUS),
};

// Gaius Vibius Afinius Gallus Veldumnianus Volusianus, "Volusianus"; August 251 - August 253
pub const VOLUSIANUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(DECIUS),
};

// Marcus Aemilius Aemilianus, "Aemilianus"; July - September 253
pub const AEMILIANUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(VOLUSIANUS),
};

// Mar. Silbannacus, "Silbannacus"; September/October 253
pub const SILBANNACUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(AEMILIANUS),
};

// Publius Licinius Valerianus, "Valerian"; September 253 - June 260
pub const VALERIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SILBANNACUS),
};

// Publius Licinius Egnatius Gallienus, "Gallienus"; September 253 - September 268
pub const GALLIENUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SILBANNACUS),
};

// Publius Licinius Cornelius Saloninus Valerianus, "Saloninus", Autumn 260
pub const SALONINUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(VALERIAN),
};

// Marcus Aurelius Claudius, "Claudius II (Gothicus)"; September 268 - August 270
pub const CLAUDIUS_II_GOTHICUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(GALLIENUS),
};

// Marcus Aurelius Claudius Quintillus, "Quintillus"; August - September 270
pub const QUINTILLUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CLAUDIUS_II_GOTHICUS),
};

// Lucius Domitius Aurelianus, "Aurelian"; August 270 - November 275
pub const AURELIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(QUINTILLUS),
};

// Marcus Claudius Tacitus, "Tacitus"; December 275 - June 276
pub const TACITUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(AURELIAN),
};

// Marcus Annius Florianus, "Florianus"; June - September 276
pub const FLORIANUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(TACITUS),
};

// Marcus Aurelius Probus, "Probus"; June 276 - September 282
pub const PROBUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(FLORIANUS),
};

// Marcus Aurelius Carus, "Carus"; September 282 - July/August 283
pub const CARUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(PROBUS),
};

// Marcus Aurelius Carinus, "Carinus"; Spring 283 - August/September 285
pub const CARINUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CARUS),
};

// Marcus Aurelius Numerianus, "Numerian"; July/August 283 - November 284
pub const NUMERIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CARUS),
};

// // // Dominate
// // Tetrarchy
// Gaius Aurelius Valerius Diocletianus, "Diocletian (Jovius)"; 20 November 284 - 1 May 305
pub const DIOCLETIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(NUMERIAN),
};

// Marcus Aurelius Valerius Maximianus, "Maximian"; 1 April 286 - 1 May 305
pub const MAXIMIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(NUMERIAN),
};

// Gaius Galerius Valerius Maximianus, "Galerius"; 1 May 305 - May 311
pub const GALERIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(MAXIMIAN),
};

// Marcus Flavius Valerius Constantius, "Constantius I (Chlorus)"; 1 May 305 - 25 July 306
pub const CONSTANTIUS_I: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(MAXIMIAN),
};

// Flavius Valerius Severus, "Severus II"; August 306 - March/April 307
pub const SEVERUS_II: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANTIUS_I),
};

// Lucius Domitius Alexander, "Alexander"; 308 - 310
pub const ALEXANDER: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SEVERUS_II),
};

// Marcus Aurelius Valerius Maxentius, "Maxentius"; 28 October 306 - 28 October 312
pub const MAXENTIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SEVERUS_II),
};

// Valerius Licinianus Licinius, "Licinius"; 11 November 308 - 19 September 324
pub const LICINIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SEVERUS_II),
};

// Galerius Valerius Maximinus, "Maximinus II (Daza)"; 310 - July 313
pub const MAXIMUS_II: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SEVERUS_II),
};

// Aurelius Valerius Valens, "Valerius Valens"; October 316 - January 317
pub const VALERIUS_VALENS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SEVERUS_II),
};

// Mar. Martinianus, "Martinian"; July - 19 September 324 ;
pub const MARTINIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SEVERUS_II),
};

// // Constantinian dynasty
// Flavius Valerius Constantinus, "Constantine I (the Great)"; 25 July 306 - 22 May 337
pub const CONSTANTINE_I: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(SEVERUS_II),
};

// Falvius Claudius Constantinus, "Constantine II"; 9 September 337 - April 340
pub const CONSTANTINE_II: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANTINE_I),
};

// Flavius Julius Constans, "Constans I"; 9 September 337 - January 350
pub const CONSTANS_I: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANTINE_I),
};

// Flavius Julius Constantius, "Constantius II"; 9 September 337 - 3 November 361
pub const CONSTANTIUS_II: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANTINE_I),
};

// Magnus Magnentius, "Magnentius"; 18 January 350 - 10 August 353
pub const MAGNENTIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANS_I),
};

// "Vetranio"; 1 March - 25 December 350
pub const VETRANIO: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANS_I),
};

// Julius Nepotianus, "Nepotianus"; 3 June - 30 June 350
pub const NEPOTIANUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANS_I),
};

// Flavius Claudius Julianus, "Julian (the Apostate)"; 3 November 361 - 26 June 363
pub const JULIAN_THE_APOSTATE: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(CONSTANTIUS_II),
};

// Jovianus, "Jovian"; 27 June 363 - 17 February 364
pub const JOVIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(JULIAN_THE_APOSTATE),
};

// Valentinianus, "Valentinian I (the Great)"; 25/26 February 364 - 17 November 375
pub const VALENTINIAN_I_THE_GREAT: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(JOVIAN),
};

// "Valens"; 28 March 364 - 9 August 378
pub const VALENS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(JOVIAN),
};

// "Procopius"; 28 September 365 - 27 May 366
pub const PROCOPIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(JOVIAN),
};

// Gratianus, "Gratian"; 17 November 375 - 25 August 383
pub const GRATIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(VALENTINIAN_I_THE_GREAT),
};

// "Magnus Maximus"; 25 August 383 - 28 August 388
pub const MAGNUS_MAXIMUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(GRATIAN),
};

// "Victor"; 383/387 - 388
pub const VICTOR: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(GRATIAN),
};

// Valentinianus, "Valentinian II"; 28 August 388 - 15 May 392
pub const VALENTINIAN_II: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(VICTOR),
};

// "Eugenius"; 22 August 392 - 6 September 394
pub const EUGENIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(VALENTINIAN_II),
};

// Theodosian dynasty
// "Theodosius I (the Great)"; 19 January 379 - 17 January 395
pub const THEODOSIUS_I: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(VALENS),
};

// "Arcadius"; 17 January 395 - 1 May 408
pub const ARCADIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(THEODOSIUS_I),
};

// "Honorius"; 17 January 395 - 15 August 423
pub const HONORIUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(THEODOSIUS_I),
};

// Flavius Claudius Constantinus, "Constantine III"; 407 - 411
pub const CONSTANTINE_III: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(ARCADIUS),
};

// "Theodosius II (the Calligrapher)"; 1 May 408 - 28 July 450
pub const THEODOSIUS_II: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(ARCADIUS),
};

// "Priscus Attalus"; late 409 - summer 410
pub const PRISCUS_ATTALUS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(ARCADIUS),
};

// "Constantius III"; 8 February - 2 September 421
pub const CONSTANTIUS_III: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(HONORIUS),
};

// "Joannes"; 20 November 423 - May 425
pub const JOANNES: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(HONORIUS),
};

// Placidus Valentinianus, "Valentinian III"; 20 November 423 - May 425
pub const VALENTINIAN_III: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(HONORIUS),
};

// Marcianus, "Marcian"; 25 August 450 - 27 January 457
pub const MARCIAN: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    // TODO(atec): multiple emperors
    predecessor: Some(THEODOSIUS_II),
};


// St. Peter, PETRVS; 30 - 64
pub const PETRVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(יֵשׁוּ),
};

// St. Linus, LINVS; 64 - 76
pub const LINVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(PETRVS),
};

// St. Cletus, CLETVS; 76 - 88
pub const CLETVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(LINVS),
};

// St. Clement I, CLEMENS; 88 - 97
pub const CLEMENS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(CLETVS),
};

// St. Evaristus, EVARISTVS; 97 - 105
pub const EVARISTVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(CLEMENS),
};

// St. Alexander I, ALEXANDER; 105 - 115
pub const ST_ALEXANDER: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(EVARISTVS),
};

// St. Sixtus I, XYSTVS; 115 - 125
pub const XYSTVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ST_ALEXANDER),
};

// St. Telesphorus, TELESPHORVS; 125 - 136
pub const TELESPHORVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(XYSTVS),
};

// St. Hyginus, HYGINVS; 136 - 140
pub const HYGINVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(TELESPHORVS),
};

// St. Pius I, PIVS; 140 - 155
pub const PIVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(HYGINVS),
};

// St. Anicetus, ANICETVS; 155 - 166/7
pub const ANICETVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(PIVS),
};

// St. Soter, SOTER; 166/7 - 174/175
pub const SOTER: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ANICETVS),
};

// St. Eleutherius, ELEVTHERIVS; 174/175 - 189
pub const ELEVTHERIVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(SOTER),
};

// St. Victor I, VICTOR; 189 - 198/199
pub const ST_VICTOR: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ELEVTHERIVS),
};

// St. Zephyrinus, ZEPHYRINVS; 198/199 - 20 December 217
pub const ZEPHYRINVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ST_VICTOR),
};

// Natalius, NATALIVS; 198/199 - 199/200
pub const NATALIVS: &Daemon = &Daemon {
    names: &[],
    words: daemon::NONE,
    deeds: &[],

    father: None,
    mother: None,
    teacher: None,

    predecessor: Some(ST_VICTOR),
};
