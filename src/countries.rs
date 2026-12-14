//! Countries for the phone-number selector: the ISO 3166-1 alpha-2 code, the
//! calling code and the country's own name, plus its name in the app's
//! language.
//!
//! Sources. English names follow the CIA World Factbook (a US government
//! work in the public domain), in its conventional short forms, and are the
//! message ids the catalogs translate. Native names are the countries' own
//! official or common names, in their own language and script. Calling
//! codes come from libphonenumber's metadata through the `phonenumber`
//! crate (a test keeps the table in step with it), so the table covers the
//! territories that crate can dial: the sovereign states and the
//! dependencies and special areas that have a calling code of their own.

use std::borrow::Cow;

use crate::i18n::{Locale, gettext};

/// One row of the selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Country {
    /// ISO 3166-1 alpha-2 code (`XK` for Kosovo, as libphonenumber has it).
    pub iso: &'static str,
    /// International calling code, without the plus.
    pub ddi: u16,
    /// The country's own name.
    pub native: &'static str,
}

/// Brazil, the default of the selector.
pub const DEFAULT_ISO: &str = "BR";

/// Every country, in ISO order.
pub const COUNTRIES: &[Country] = &[
    Country {
        iso: "AC",
        ddi: 247,
        native: "Ascension Island",
    },
    Country {
        iso: "AD",
        ddi: 376,
        native: "Andorra",
    },
    Country {
        iso: "AE",
        ddi: 971,
        native: "الإمارات العربية المتحدة",
    },
    Country {
        iso: "AF",
        ddi: 93,
        native: "افغانستان",
    },
    Country {
        iso: "AG",
        ddi: 1,
        native: "Antigua and Barbuda",
    },
    Country {
        iso: "AI",
        ddi: 1,
        native: "Anguilla",
    },
    Country {
        iso: "AL",
        ddi: 355,
        native: "Shqipëria",
    },
    Country {
        iso: "AM",
        ddi: 374,
        native: "Հայաստան",
    },
    Country {
        iso: "AO",
        ddi: 244,
        native: "Angola",
    },
    Country {
        iso: "AR",
        ddi: 54,
        native: "Argentina",
    },
    Country {
        iso: "AS",
        ddi: 1,
        native: "Amerika Sāmoa",
    },
    Country {
        iso: "AT",
        ddi: 43,
        native: "Österreich",
    },
    Country {
        iso: "AU",
        ddi: 61,
        native: "Australia",
    },
    Country {
        iso: "AW",
        ddi: 297,
        native: "Aruba",
    },
    Country {
        iso: "AX",
        ddi: 358,
        native: "Åland",
    },
    Country {
        iso: "AZ",
        ddi: 994,
        native: "Azərbaycan",
    },
    Country {
        iso: "BA",
        ddi: 387,
        native: "Bosna i Hercegovina",
    },
    Country {
        iso: "BB",
        ddi: 1,
        native: "Barbados",
    },
    Country {
        iso: "BD",
        ddi: 880,
        native: "বাংলাদেশ",
    },
    Country {
        iso: "BE",
        ddi: 32,
        native: "België",
    },
    Country {
        iso: "BF",
        ddi: 226,
        native: "Burkina Faso",
    },
    Country {
        iso: "BG",
        ddi: 359,
        native: "България",
    },
    Country {
        iso: "BH",
        ddi: 973,
        native: "البحرين",
    },
    Country {
        iso: "BI",
        ddi: 257,
        native: "Burundi",
    },
    Country {
        iso: "BJ",
        ddi: 229,
        native: "Bénin",
    },
    Country {
        iso: "BL",
        ddi: 590,
        native: "Saint-Barthélemy",
    },
    Country {
        iso: "BM",
        ddi: 1,
        native: "Bermuda",
    },
    Country {
        iso: "BN",
        ddi: 673,
        native: "Brunei",
    },
    Country {
        iso: "BO",
        ddi: 591,
        native: "Bolivia",
    },
    Country {
        iso: "BQ",
        ddi: 599,
        native: "Caribisch Nederland",
    },
    Country {
        iso: "BR",
        ddi: 55,
        native: "Brasil",
    },
    Country {
        iso: "BS",
        ddi: 1,
        native: "The Bahamas",
    },
    Country {
        iso: "BT",
        ddi: 975,
        native: "འབྲུག",
    },
    Country {
        iso: "BW",
        ddi: 267,
        native: "Botswana",
    },
    Country {
        iso: "BY",
        ddi: 375,
        native: "Беларусь",
    },
    Country {
        iso: "BZ",
        ddi: 501,
        native: "Belize",
    },
    Country {
        iso: "CA",
        ddi: 1,
        native: "Canada",
    },
    Country {
        iso: "CC",
        ddi: 61,
        native: "Cocos (Keeling) Islands",
    },
    Country {
        iso: "CD",
        ddi: 243,
        native: "République démocratique du Congo",
    },
    Country {
        iso: "CF",
        ddi: 236,
        native: "Centrafrique",
    },
    Country {
        iso: "CG",
        ddi: 242,
        native: "Congo",
    },
    Country {
        iso: "CH",
        ddi: 41,
        native: "Schweiz",
    },
    Country {
        iso: "CI",
        ddi: 225,
        native: "Côte d'Ivoire",
    },
    Country {
        iso: "CK",
        ddi: 682,
        native: "Kūki 'Āirani",
    },
    Country {
        iso: "CL",
        ddi: 56,
        native: "Chile",
    },
    Country {
        iso: "CM",
        ddi: 237,
        native: "Cameroun",
    },
    Country {
        iso: "CN",
        ddi: 86,
        native: "中国",
    },
    Country {
        iso: "CO",
        ddi: 57,
        native: "Colombia",
    },
    Country {
        iso: "CR",
        ddi: 506,
        native: "Costa Rica",
    },
    Country {
        iso: "CU",
        ddi: 53,
        native: "Cuba",
    },
    Country {
        iso: "CV",
        ddi: 238,
        native: "Cabo Verde",
    },
    Country {
        iso: "CW",
        ddi: 599,
        native: "Curaçao",
    },
    Country {
        iso: "CX",
        ddi: 61,
        native: "Christmas Island",
    },
    Country {
        iso: "CY",
        ddi: 357,
        native: "Κύπρος",
    },
    Country {
        iso: "CZ",
        ddi: 420,
        native: "Česko",
    },
    Country {
        iso: "DE",
        ddi: 49,
        native: "Deutschland",
    },
    Country {
        iso: "DJ",
        ddi: 253,
        native: "Djibouti",
    },
    Country {
        iso: "DK",
        ddi: 45,
        native: "Danmark",
    },
    Country {
        iso: "DM",
        ddi: 1,
        native: "Dominica",
    },
    Country {
        iso: "DO",
        ddi: 1,
        native: "República Dominicana",
    },
    Country {
        iso: "DZ",
        ddi: 213,
        native: "الجزائر",
    },
    Country {
        iso: "EC",
        ddi: 593,
        native: "Ecuador",
    },
    Country {
        iso: "EE",
        ddi: 372,
        native: "Eesti",
    },
    Country {
        iso: "EG",
        ddi: 20,
        native: "مصر",
    },
    Country {
        iso: "EH",
        ddi: 212,
        native: "الصحراء الغربية",
    },
    Country {
        iso: "ER",
        ddi: 291,
        native: "ኤርትራ",
    },
    Country {
        iso: "ES",
        ddi: 34,
        native: "España",
    },
    Country {
        iso: "ET",
        ddi: 251,
        native: "ኢትዮጵያ",
    },
    Country {
        iso: "FI",
        ddi: 358,
        native: "Suomi",
    },
    Country {
        iso: "FJ",
        ddi: 679,
        native: "Fiji",
    },
    Country {
        iso: "FK",
        ddi: 500,
        native: "Falkland Islands",
    },
    Country {
        iso: "FM",
        ddi: 691,
        native: "Micronesia",
    },
    Country {
        iso: "FO",
        ddi: 298,
        native: "Føroyar",
    },
    Country {
        iso: "FR",
        ddi: 33,
        native: "France",
    },
    Country {
        iso: "GA",
        ddi: 241,
        native: "Gabon",
    },
    Country {
        iso: "GB",
        ddi: 44,
        native: "United Kingdom",
    },
    Country {
        iso: "GD",
        ddi: 1,
        native: "Grenada",
    },
    Country {
        iso: "GE",
        ddi: 995,
        native: "საქართველო",
    },
    Country {
        iso: "GF",
        ddi: 594,
        native: "Guyane",
    },
    Country {
        iso: "GG",
        ddi: 44,
        native: "Guernsey",
    },
    Country {
        iso: "GH",
        ddi: 233,
        native: "Ghana",
    },
    Country {
        iso: "GI",
        ddi: 350,
        native: "Gibraltar",
    },
    Country {
        iso: "GL",
        ddi: 299,
        native: "Kalaallit Nunaat",
    },
    Country {
        iso: "GM",
        ddi: 220,
        native: "The Gambia",
    },
    Country {
        iso: "GN",
        ddi: 224,
        native: "Guinée",
    },
    Country {
        iso: "GP",
        ddi: 590,
        native: "Guadeloupe",
    },
    Country {
        iso: "GQ",
        ddi: 240,
        native: "Guinea Ecuatorial",
    },
    Country {
        iso: "GR",
        ddi: 30,
        native: "Ελλάδα",
    },
    Country {
        iso: "GT",
        ddi: 502,
        native: "Guatemala",
    },
    Country {
        iso: "GU",
        ddi: 1,
        native: "Guåhan",
    },
    Country {
        iso: "GW",
        ddi: 245,
        native: "Guiné-Bissau",
    },
    Country {
        iso: "GY",
        ddi: 592,
        native: "Guyana",
    },
    Country {
        iso: "HK",
        ddi: 852,
        native: "香港",
    },
    Country {
        iso: "HN",
        ddi: 504,
        native: "Honduras",
    },
    Country {
        iso: "HR",
        ddi: 385,
        native: "Hrvatska",
    },
    Country {
        iso: "HT",
        ddi: 509,
        native: "Haïti",
    },
    Country {
        iso: "HU",
        ddi: 36,
        native: "Magyarország",
    },
    Country {
        iso: "ID",
        ddi: 62,
        native: "Indonesia",
    },
    Country {
        iso: "IE",
        ddi: 353,
        native: "Éire",
    },
    Country {
        iso: "IL",
        ddi: 972,
        native: "ישראל",
    },
    Country {
        iso: "IM",
        ddi: 44,
        native: "Isle of Man",
    },
    Country {
        iso: "IN",
        ddi: 91,
        native: "भारत",
    },
    Country {
        iso: "IO",
        ddi: 246,
        native: "British Indian Ocean Territory",
    },
    Country {
        iso: "IQ",
        ddi: 964,
        native: "العراق",
    },
    Country {
        iso: "IR",
        ddi: 98,
        native: "ایران",
    },
    Country {
        iso: "IS",
        ddi: 354,
        native: "Ísland",
    },
    Country {
        iso: "IT",
        ddi: 39,
        native: "Italia",
    },
    Country {
        iso: "JE",
        ddi: 44,
        native: "Jersey",
    },
    Country {
        iso: "JM",
        ddi: 1,
        native: "Jamaica",
    },
    Country {
        iso: "JO",
        ddi: 962,
        native: "الأردن",
    },
    Country {
        iso: "JP",
        ddi: 81,
        native: "日本",
    },
    Country {
        iso: "KE",
        ddi: 254,
        native: "Kenya",
    },
    Country {
        iso: "KG",
        ddi: 996,
        native: "Кыргызстан",
    },
    Country {
        iso: "KH",
        ddi: 855,
        native: "កម្ពុជា",
    },
    Country {
        iso: "KI",
        ddi: 686,
        native: "Kiribati",
    },
    Country {
        iso: "KM",
        ddi: 269,
        native: "Komori",
    },
    Country {
        iso: "KN",
        ddi: 1,
        native: "Saint Kitts and Nevis",
    },
    Country {
        iso: "KP",
        ddi: 850,
        native: "조선",
    },
    Country {
        iso: "KR",
        ddi: 82,
        native: "대한민국",
    },
    Country {
        iso: "KW",
        ddi: 965,
        native: "الكويت",
    },
    Country {
        iso: "KY",
        ddi: 1,
        native: "Cayman Islands",
    },
    Country {
        iso: "KZ",
        ddi: 7,
        native: "Қазақстан",
    },
    Country {
        iso: "LA",
        ddi: 856,
        native: "ລາວ",
    },
    Country {
        iso: "LB",
        ddi: 961,
        native: "لبنان",
    },
    Country {
        iso: "LC",
        ddi: 1,
        native: "Saint Lucia",
    },
    Country {
        iso: "LI",
        ddi: 423,
        native: "Liechtenstein",
    },
    Country {
        iso: "LK",
        ddi: 94,
        native: "ශ්‍රී ලංකාව",
    },
    Country {
        iso: "LR",
        ddi: 231,
        native: "Liberia",
    },
    Country {
        iso: "LS",
        ddi: 266,
        native: "Lesotho",
    },
    Country {
        iso: "LT",
        ddi: 370,
        native: "Lietuva",
    },
    Country {
        iso: "LU",
        ddi: 352,
        native: "Lëtzebuerg",
    },
    Country {
        iso: "LV",
        ddi: 371,
        native: "Latvija",
    },
    Country {
        iso: "LY",
        ddi: 218,
        native: "ليبيا",
    },
    Country {
        iso: "MA",
        ddi: 212,
        native: "المغرب",
    },
    Country {
        iso: "MC",
        ddi: 377,
        native: "Monaco",
    },
    Country {
        iso: "MD",
        ddi: 373,
        native: "Moldova",
    },
    Country {
        iso: "ME",
        ddi: 382,
        native: "Crna Gora",
    },
    Country {
        iso: "MF",
        ddi: 590,
        native: "Saint-Martin",
    },
    Country {
        iso: "MG",
        ddi: 261,
        native: "Madagasikara",
    },
    Country {
        iso: "MH",
        ddi: 692,
        native: "Marshall Islands",
    },
    Country {
        iso: "MK",
        ddi: 389,
        native: "Северна Македонија",
    },
    Country {
        iso: "ML",
        ddi: 223,
        native: "Mali",
    },
    Country {
        iso: "MM",
        ddi: 95,
        native: "မြန်မာ",
    },
    Country {
        iso: "MN",
        ddi: 976,
        native: "Монгол Улс",
    },
    Country {
        iso: "MO",
        ddi: 853,
        native: "澳門",
    },
    Country {
        iso: "MP",
        ddi: 1,
        native: "Northern Mariana Islands",
    },
    Country {
        iso: "MQ",
        ddi: 596,
        native: "Martinique",
    },
    Country {
        iso: "MR",
        ddi: 222,
        native: "موريتانيا",
    },
    Country {
        iso: "MS",
        ddi: 1,
        native: "Montserrat",
    },
    Country {
        iso: "MT",
        ddi: 356,
        native: "Malta",
    },
    Country {
        iso: "MU",
        ddi: 230,
        native: "Maurice",
    },
    Country {
        iso: "MV",
        ddi: 960,
        native: "ދިވެހިރާއްޖެ",
    },
    Country {
        iso: "MW",
        ddi: 265,
        native: "Malawi",
    },
    Country {
        iso: "MX",
        ddi: 52,
        native: "México",
    },
    Country {
        iso: "MY",
        ddi: 60,
        native: "Malaysia",
    },
    Country {
        iso: "MZ",
        ddi: 258,
        native: "Moçambique",
    },
    Country {
        iso: "NA",
        ddi: 264,
        native: "Namibia",
    },
    Country {
        iso: "NC",
        ddi: 687,
        native: "Nouvelle-Calédonie",
    },
    Country {
        iso: "NE",
        ddi: 227,
        native: "Niger",
    },
    Country {
        iso: "NF",
        ddi: 672,
        native: "Norfolk Island",
    },
    Country {
        iso: "NG",
        ddi: 234,
        native: "Nigeria",
    },
    Country {
        iso: "NI",
        ddi: 505,
        native: "Nicaragua",
    },
    Country {
        iso: "NL",
        ddi: 31,
        native: "Nederland",
    },
    Country {
        iso: "NO",
        ddi: 47,
        native: "Norge",
    },
    Country {
        iso: "NP",
        ddi: 977,
        native: "नेपाल",
    },
    Country {
        iso: "NR",
        ddi: 674,
        native: "Naoero",
    },
    Country {
        iso: "NU",
        ddi: 683,
        native: "Niuē",
    },
    Country {
        iso: "NZ",
        ddi: 64,
        native: "New Zealand",
    },
    Country {
        iso: "OM",
        ddi: 968,
        native: "عُمان",
    },
    Country {
        iso: "PA",
        ddi: 507,
        native: "Panamá",
    },
    Country {
        iso: "PE",
        ddi: 51,
        native: "Perú",
    },
    Country {
        iso: "PF",
        ddi: 689,
        native: "Polynésie française",
    },
    Country {
        iso: "PG",
        ddi: 675,
        native: "Papua Niugini",
    },
    Country {
        iso: "PH",
        ddi: 63,
        native: "Pilipinas",
    },
    Country {
        iso: "PK",
        ddi: 92,
        native: "پاکستان",
    },
    Country {
        iso: "PL",
        ddi: 48,
        native: "Polska",
    },
    Country {
        iso: "PM",
        ddi: 508,
        native: "Saint-Pierre-et-Miquelon",
    },
    Country {
        iso: "PR",
        ddi: 1,
        native: "Puerto Rico",
    },
    Country {
        iso: "PS",
        ddi: 970,
        native: "فلسطين",
    },
    Country {
        iso: "PT",
        ddi: 351,
        native: "Portugal",
    },
    Country {
        iso: "PW",
        ddi: 680,
        native: "Palau",
    },
    Country {
        iso: "PY",
        ddi: 595,
        native: "Paraguay",
    },
    Country {
        iso: "QA",
        ddi: 974,
        native: "قطر",
    },
    Country {
        iso: "RE",
        ddi: 262,
        native: "La Réunion",
    },
    Country {
        iso: "RO",
        ddi: 40,
        native: "România",
    },
    Country {
        iso: "RS",
        ddi: 381,
        native: "Србија",
    },
    Country {
        iso: "RU",
        ddi: 7,
        native: "Россия",
    },
    Country {
        iso: "RW",
        ddi: 250,
        native: "Rwanda",
    },
    Country {
        iso: "SA",
        ddi: 966,
        native: "السعودية",
    },
    Country {
        iso: "SB",
        ddi: 677,
        native: "Solomon Islands",
    },
    Country {
        iso: "SC",
        ddi: 248,
        native: "Seychelles",
    },
    Country {
        iso: "SD",
        ddi: 249,
        native: "السودان",
    },
    Country {
        iso: "SE",
        ddi: 46,
        native: "Sverige",
    },
    Country {
        iso: "SG",
        ddi: 65,
        native: "Singapore",
    },
    Country {
        iso: "SH",
        ddi: 290,
        native: "Saint Helena",
    },
    Country {
        iso: "SI",
        ddi: 386,
        native: "Slovenija",
    },
    Country {
        iso: "SJ",
        ddi: 47,
        native: "Svalbard og Jan Mayen",
    },
    Country {
        iso: "SK",
        ddi: 421,
        native: "Slovensko",
    },
    Country {
        iso: "SL",
        ddi: 232,
        native: "Sierra Leone",
    },
    Country {
        iso: "SM",
        ddi: 378,
        native: "San Marino",
    },
    Country {
        iso: "SN",
        ddi: 221,
        native: "Sénégal",
    },
    Country {
        iso: "SO",
        ddi: 252,
        native: "Soomaaliya",
    },
    Country {
        iso: "SR",
        ddi: 597,
        native: "Suriname",
    },
    Country {
        iso: "SS",
        ddi: 211,
        native: "South Sudan",
    },
    Country {
        iso: "ST",
        ddi: 239,
        native: "São Tomé e Príncipe",
    },
    Country {
        iso: "SV",
        ddi: 503,
        native: "El Salvador",
    },
    Country {
        iso: "SX",
        ddi: 1,
        native: "Sint Maarten",
    },
    Country {
        iso: "SY",
        ddi: 963,
        native: "سوريا",
    },
    Country {
        iso: "SZ",
        ddi: 268,
        native: "eSwatini",
    },
    Country {
        iso: "TA",
        ddi: 290,
        native: "Tristan da Cunha",
    },
    Country {
        iso: "TC",
        ddi: 1,
        native: "Turks and Caicos Islands",
    },
    Country {
        iso: "TD",
        ddi: 235,
        native: "Tchad",
    },
    Country {
        iso: "TG",
        ddi: 228,
        native: "Togo",
    },
    Country {
        iso: "TH",
        ddi: 66,
        native: "ประเทศไทย",
    },
    Country {
        iso: "TJ",
        ddi: 992,
        native: "Тоҷикистон",
    },
    Country {
        iso: "TK",
        ddi: 690,
        native: "Tokelau",
    },
    Country {
        iso: "TL",
        ddi: 670,
        native: "Timor-Leste",
    },
    Country {
        iso: "TM",
        ddi: 993,
        native: "Türkmenistan",
    },
    Country {
        iso: "TN",
        ddi: 216,
        native: "تونس",
    },
    Country {
        iso: "TO",
        ddi: 676,
        native: "Tonga",
    },
    Country {
        iso: "TR",
        ddi: 90,
        native: "Türkiye",
    },
    Country {
        iso: "TT",
        ddi: 1,
        native: "Trinidad and Tobago",
    },
    Country {
        iso: "TV",
        ddi: 688,
        native: "Tuvalu",
    },
    Country {
        iso: "TW",
        ddi: 886,
        native: "臺灣",
    },
    Country {
        iso: "TZ",
        ddi: 255,
        native: "Tanzania",
    },
    Country {
        iso: "UA",
        ddi: 380,
        native: "Україна",
    },
    Country {
        iso: "UG",
        ddi: 256,
        native: "Uganda",
    },
    Country {
        iso: "US",
        ddi: 1,
        native: "United States",
    },
    Country {
        iso: "UY",
        ddi: 598,
        native: "Uruguay",
    },
    Country {
        iso: "UZ",
        ddi: 998,
        native: "Oʻzbekiston",
    },
    Country {
        iso: "VA",
        ddi: 39,
        native: "Città del Vaticano",
    },
    Country {
        iso: "VC",
        ddi: 1,
        native: "Saint Vincent and the Grenadines",
    },
    Country {
        iso: "VE",
        ddi: 58,
        native: "Venezuela",
    },
    Country {
        iso: "VG",
        ddi: 1,
        native: "British Virgin Islands",
    },
    Country {
        iso: "VI",
        ddi: 1,
        native: "U.S. Virgin Islands",
    },
    Country {
        iso: "VN",
        ddi: 84,
        native: "Việt Nam",
    },
    Country {
        iso: "VU",
        ddi: 678,
        native: "Vanuatu",
    },
    Country {
        iso: "WF",
        ddi: 681,
        native: "Wallis-et-Futuna",
    },
    Country {
        iso: "WS",
        ddi: 685,
        native: "Sāmoa",
    },
    Country {
        iso: "XK",
        ddi: 383,
        native: "Kosova",
    },
    Country {
        iso: "YE",
        ddi: 967,
        native: "اليمن",
    },
    Country {
        iso: "YT",
        ddi: 262,
        native: "Mayotte",
    },
    Country {
        iso: "ZA",
        ddi: 27,
        native: "South Africa",
    },
    Country {
        iso: "ZM",
        ddi: 260,
        native: "Zambia",
    },
    Country {
        iso: "ZW",
        ddi: 263,
        native: "Zimbabwe",
    },
];

/// The country with this ISO code.
pub fn by_iso(iso: &str) -> Option<&'static Country> {
    COUNTRIES.iter().find(|country| country.iso == iso)
}

/// The name of a country in the app's language. One literal for each call:
/// the extractor reads the literal as the message id.
pub fn name(locale: Locale, iso: &str) -> Cow<'static, str> {
    match iso {
        "AC" => gettext(locale, "Ascension Island"),
        "AD" => gettext(locale, "Andorra"),
        "AE" => gettext(locale, "United Arab Emirates"),
        "AF" => gettext(locale, "Afghanistan"),
        "AG" => gettext(locale, "Antigua and Barbuda"),
        "AI" => gettext(locale, "Anguilla"),
        "AL" => gettext(locale, "Albania"),
        "AM" => gettext(locale, "Armenia"),
        "AO" => gettext(locale, "Angola"),
        "AR" => gettext(locale, "Argentina"),
        "AS" => gettext(locale, "American Samoa"),
        "AT" => gettext(locale, "Austria"),
        "AU" => gettext(locale, "Australia"),
        "AW" => gettext(locale, "Aruba"),
        "AX" => gettext(locale, "Aland Islands"),
        "AZ" => gettext(locale, "Azerbaijan"),
        "BA" => gettext(locale, "Bosnia and Herzegovina"),
        "BB" => gettext(locale, "Barbados"),
        "BD" => gettext(locale, "Bangladesh"),
        "BE" => gettext(locale, "Belgium"),
        "BF" => gettext(locale, "Burkina Faso"),
        "BG" => gettext(locale, "Bulgaria"),
        "BH" => gettext(locale, "Bahrain"),
        "BI" => gettext(locale, "Burundi"),
        "BJ" => gettext(locale, "Benin"),
        "BL" => gettext(locale, "Saint Barthelemy"),
        "BM" => gettext(locale, "Bermuda"),
        "BN" => gettext(locale, "Brunei"),
        "BO" => gettext(locale, "Bolivia"),
        "BQ" => gettext(locale, "Caribbean Netherlands"),
        "BR" => gettext(locale, "Brazil"),
        "BS" => gettext(locale, "The Bahamas"),
        "BT" => gettext(locale, "Bhutan"),
        "BW" => gettext(locale, "Botswana"),
        "BY" => gettext(locale, "Belarus"),
        "BZ" => gettext(locale, "Belize"),
        "CA" => gettext(locale, "Canada"),
        "CC" => gettext(locale, "Cocos (Keeling) Islands"),
        "CD" => gettext(locale, "Democratic Republic of the Congo"),
        "CF" => gettext(locale, "Central African Republic"),
        "CG" => gettext(locale, "Republic of the Congo"),
        "CH" => gettext(locale, "Switzerland"),
        "CI" => gettext(locale, "Cote d'Ivoire"),
        "CK" => gettext(locale, "Cook Islands"),
        "CL" => gettext(locale, "Chile"),
        "CM" => gettext(locale, "Cameroon"),
        "CN" => gettext(locale, "China"),
        "CO" => gettext(locale, "Colombia"),
        "CR" => gettext(locale, "Costa Rica"),
        "CU" => gettext(locale, "Cuba"),
        "CV" => gettext(locale, "Cabo Verde"),
        "CW" => gettext(locale, "Curacao"),
        "CX" => gettext(locale, "Christmas Island"),
        "CY" => gettext(locale, "Cyprus"),
        "CZ" => gettext(locale, "Czechia"),
        "DE" => gettext(locale, "Germany"),
        "DJ" => gettext(locale, "Djibouti"),
        "DK" => gettext(locale, "Denmark"),
        "DM" => gettext(locale, "Dominica"),
        "DO" => gettext(locale, "Dominican Republic"),
        "DZ" => gettext(locale, "Algeria"),
        "EC" => gettext(locale, "Ecuador"),
        "EE" => gettext(locale, "Estonia"),
        "EG" => gettext(locale, "Egypt"),
        "EH" => gettext(locale, "Western Sahara"),
        "ER" => gettext(locale, "Eritrea"),
        "ES" => gettext(locale, "Spain"),
        "ET" => gettext(locale, "Ethiopia"),
        "FI" => gettext(locale, "Finland"),
        "FJ" => gettext(locale, "Fiji"),
        "FK" => gettext(locale, "Falkland Islands"),
        "FM" => gettext(locale, "Micronesia"),
        "FO" => gettext(locale, "Faroe Islands"),
        "FR" => gettext(locale, "France"),
        "GA" => gettext(locale, "Gabon"),
        "GB" => gettext(locale, "United Kingdom"),
        "GD" => gettext(locale, "Grenada"),
        "GE" => gettext(locale, "Georgia"),
        "GF" => gettext(locale, "French Guiana"),
        "GG" => gettext(locale, "Guernsey"),
        "GH" => gettext(locale, "Ghana"),
        "GI" => gettext(locale, "Gibraltar"),
        "GL" => gettext(locale, "Greenland"),
        "GM" => gettext(locale, "The Gambia"),
        "GN" => gettext(locale, "Guinea"),
        "GP" => gettext(locale, "Guadeloupe"),
        "GQ" => gettext(locale, "Equatorial Guinea"),
        "GR" => gettext(locale, "Greece"),
        "GT" => gettext(locale, "Guatemala"),
        "GU" => gettext(locale, "Guam"),
        "GW" => gettext(locale, "Guinea-Bissau"),
        "GY" => gettext(locale, "Guyana"),
        "HK" => gettext(locale, "Hong Kong"),
        "HN" => gettext(locale, "Honduras"),
        "HR" => gettext(locale, "Croatia"),
        "HT" => gettext(locale, "Haiti"),
        "HU" => gettext(locale, "Hungary"),
        "ID" => gettext(locale, "Indonesia"),
        "IE" => gettext(locale, "Ireland"),
        "IL" => gettext(locale, "Israel"),
        "IM" => gettext(locale, "Isle of Man"),
        "IN" => gettext(locale, "India"),
        "IO" => gettext(locale, "British Indian Ocean Territory"),
        "IQ" => gettext(locale, "Iraq"),
        "IR" => gettext(locale, "Iran"),
        "IS" => gettext(locale, "Iceland"),
        "IT" => gettext(locale, "Italy"),
        "JE" => gettext(locale, "Jersey"),
        "JM" => gettext(locale, "Jamaica"),
        "JO" => gettext(locale, "Jordan"),
        "JP" => gettext(locale, "Japan"),
        "KE" => gettext(locale, "Kenya"),
        "KG" => gettext(locale, "Kyrgyzstan"),
        "KH" => gettext(locale, "Cambodia"),
        "KI" => gettext(locale, "Kiribati"),
        "KM" => gettext(locale, "Comoros"),
        "KN" => gettext(locale, "Saint Kitts and Nevis"),
        "KP" => gettext(locale, "North Korea"),
        "KR" => gettext(locale, "South Korea"),
        "KW" => gettext(locale, "Kuwait"),
        "KY" => gettext(locale, "Cayman Islands"),
        "KZ" => gettext(locale, "Kazakhstan"),
        "LA" => gettext(locale, "Laos"),
        "LB" => gettext(locale, "Lebanon"),
        "LC" => gettext(locale, "Saint Lucia"),
        "LI" => gettext(locale, "Liechtenstein"),
        "LK" => gettext(locale, "Sri Lanka"),
        "LR" => gettext(locale, "Liberia"),
        "LS" => gettext(locale, "Lesotho"),
        "LT" => gettext(locale, "Lithuania"),
        "LU" => gettext(locale, "Luxembourg"),
        "LV" => gettext(locale, "Latvia"),
        "LY" => gettext(locale, "Libya"),
        "MA" => gettext(locale, "Morocco"),
        "MC" => gettext(locale, "Monaco"),
        "MD" => gettext(locale, "Moldova"),
        "ME" => gettext(locale, "Montenegro"),
        "MF" => gettext(locale, "Saint Martin"),
        "MG" => gettext(locale, "Madagascar"),
        "MH" => gettext(locale, "Marshall Islands"),
        "MK" => gettext(locale, "North Macedonia"),
        "ML" => gettext(locale, "Mali"),
        "MM" => gettext(locale, "Burma"),
        "MN" => gettext(locale, "Mongolia"),
        "MO" => gettext(locale, "Macau"),
        "MP" => gettext(locale, "Northern Mariana Islands"),
        "MQ" => gettext(locale, "Martinique"),
        "MR" => gettext(locale, "Mauritania"),
        "MS" => gettext(locale, "Montserrat"),
        "MT" => gettext(locale, "Malta"),
        "MU" => gettext(locale, "Mauritius"),
        "MV" => gettext(locale, "Maldives"),
        "MW" => gettext(locale, "Malawi"),
        "MX" => gettext(locale, "Mexico"),
        "MY" => gettext(locale, "Malaysia"),
        "MZ" => gettext(locale, "Mozambique"),
        "NA" => gettext(locale, "Namibia"),
        "NC" => gettext(locale, "New Caledonia"),
        "NE" => gettext(locale, "Niger"),
        "NF" => gettext(locale, "Norfolk Island"),
        "NG" => gettext(locale, "Nigeria"),
        "NI" => gettext(locale, "Nicaragua"),
        "NL" => gettext(locale, "Netherlands"),
        "NO" => gettext(locale, "Norway"),
        "NP" => gettext(locale, "Nepal"),
        "NR" => gettext(locale, "Nauru"),
        "NU" => gettext(locale, "Niue"),
        "NZ" => gettext(locale, "New Zealand"),
        "OM" => gettext(locale, "Oman"),
        "PA" => gettext(locale, "Panama"),
        "PE" => gettext(locale, "Peru"),
        "PF" => gettext(locale, "French Polynesia"),
        "PG" => gettext(locale, "Papua New Guinea"),
        "PH" => gettext(locale, "Philippines"),
        "PK" => gettext(locale, "Pakistan"),
        "PL" => gettext(locale, "Poland"),
        "PM" => gettext(locale, "Saint Pierre and Miquelon"),
        "PR" => gettext(locale, "Puerto Rico"),
        "PS" => gettext(locale, "Palestine"),
        "PT" => gettext(locale, "Portugal"),
        "PW" => gettext(locale, "Palau"),
        "PY" => gettext(locale, "Paraguay"),
        "QA" => gettext(locale, "Qatar"),
        "RE" => gettext(locale, "Reunion"),
        "RO" => gettext(locale, "Romania"),
        "RS" => gettext(locale, "Serbia"),
        "RU" => gettext(locale, "Russia"),
        "RW" => gettext(locale, "Rwanda"),
        "SA" => gettext(locale, "Saudi Arabia"),
        "SB" => gettext(locale, "Solomon Islands"),
        "SC" => gettext(locale, "Seychelles"),
        "SD" => gettext(locale, "Sudan"),
        "SE" => gettext(locale, "Sweden"),
        "SG" => gettext(locale, "Singapore"),
        "SH" => gettext(locale, "Saint Helena"),
        "SI" => gettext(locale, "Slovenia"),
        "SJ" => gettext(locale, "Svalbard and Jan Mayen"),
        "SK" => gettext(locale, "Slovakia"),
        "SL" => gettext(locale, "Sierra Leone"),
        "SM" => gettext(locale, "San Marino"),
        "SN" => gettext(locale, "Senegal"),
        "SO" => gettext(locale, "Somalia"),
        "SR" => gettext(locale, "Suriname"),
        "SS" => gettext(locale, "South Sudan"),
        "ST" => gettext(locale, "Sao Tome and Principe"),
        "SV" => gettext(locale, "El Salvador"),
        "SX" => gettext(locale, "Sint Maarten"),
        "SY" => gettext(locale, "Syria"),
        "SZ" => gettext(locale, "Eswatini"),
        "TA" => gettext(locale, "Tristan da Cunha"),
        "TC" => gettext(locale, "Turks and Caicos Islands"),
        "TD" => gettext(locale, "Chad"),
        "TG" => gettext(locale, "Togo"),
        "TH" => gettext(locale, "Thailand"),
        "TJ" => gettext(locale, "Tajikistan"),
        "TK" => gettext(locale, "Tokelau"),
        "TL" => gettext(locale, "Timor-Leste"),
        "TM" => gettext(locale, "Turkmenistan"),
        "TN" => gettext(locale, "Tunisia"),
        "TO" => gettext(locale, "Tonga"),
        "TR" => gettext(locale, "Turkey"),
        "TT" => gettext(locale, "Trinidad and Tobago"),
        "TV" => gettext(locale, "Tuvalu"),
        "TW" => gettext(locale, "Taiwan"),
        "TZ" => gettext(locale, "Tanzania"),
        "UA" => gettext(locale, "Ukraine"),
        "UG" => gettext(locale, "Uganda"),
        "US" => gettext(locale, "United States"),
        "UY" => gettext(locale, "Uruguay"),
        "UZ" => gettext(locale, "Uzbekistan"),
        "VA" => gettext(locale, "Holy See (Vatican City)"),
        "VC" => gettext(locale, "Saint Vincent and the Grenadines"),
        "VE" => gettext(locale, "Venezuela"),
        "VG" => gettext(locale, "British Virgin Islands"),
        "VI" => gettext(locale, "U.S. Virgin Islands"),
        "VN" => gettext(locale, "Vietnam"),
        "VU" => gettext(locale, "Vanuatu"),
        "WF" => gettext(locale, "Wallis and Futuna"),
        "WS" => gettext(locale, "Samoa"),
        "XK" => gettext(locale, "Kosovo"),
        "YE" => gettext(locale, "Yemen"),
        "YT" => gettext(locale, "Mayotte"),
        "ZA" => gettext(locale, "South Africa"),
        "ZM" => gettext(locale, "Zambia"),
        "ZW" => gettext(locale, "Zimbabwe"),
        _ => Cow::Borrowed(""),
    }
}

/// The flag emoji of a country: its two ISO letters as regional indicators.
pub fn flag(iso: &str) -> String {
    iso.chars()
        .filter(char::is_ascii_uppercase)
        .filter_map(|letter| char::from_u32(0x1F1E6 + (letter as u32 - 'A' as u32)))
        .collect()
}

/// The digits of `text`, and nothing else: a phone number is typed as digits.
pub fn digits_only(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// `text` in lower case and without the accents of the Latin letters, so a
/// search finds "Cote d'Ivoire" typed as "côte" and "Åland" as "aland".
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|letter| match letter {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'ď' | 'đ' => 'd',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
            'ğ' => 'g',
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' => 'i',
            'ł' => 'l',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
            'ř' => 'r',
            'ś' | 'š' | 'ş' | 'ș' => 's',
            'ť' | 'ț' => 't',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            other => other,
        })
        .collect()
}

/// The countries a search finds, in the order of their names in the app's
/// language. The query matches the name in that language, the native name,
/// the ISO code or the calling code (with or without the plus); an empty
/// query finds every country.
pub fn search(locale: Locale, query: &str) -> Vec<&'static Country> {
    let needle = fold(query.trim());
    let code = needle.trim_start_matches('+');
    let mut found: Vec<(String, &'static Country)> = COUNTRIES
        .iter()
        .filter_map(|country| {
            let local = fold(&name(locale, country.iso));
            let hit = needle.is_empty()
                || local.contains(&needle)
                || fold(country.native).contains(&needle)
                || (code.len() >= 2 && country.iso.eq_ignore_ascii_case(code))
                || (!code.is_empty()
                    && code.bytes().all(|byte| byte.is_ascii_digit())
                    && country.ddi.to_string().starts_with(code));
            hit.then_some((local, country))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found.into_iter().map(|(_, country)| country).collect()
}

/// Whether `digits`, typed in `country`, are a valid number there.
pub fn valid(country: &Country, digits: &str) -> bool {
    if digits.is_empty() {
        return false;
    }
    country
        .iso
        .parse::<phonenumber::country::Id>()
        .ok()
        .and_then(|id| phonenumber::parse(Some(id), digits).ok())
        .is_some_and(|number| phonenumber::is_valid(&number))
}

/// The country with this ISO code, or Brazil for one the table lacks.
pub fn lookup(iso: &str) -> &'static Country {
    by_iso(iso)
        .or_else(|| by_iso(DEFAULT_ISO))
        .unwrap_or(&COUNTRIES[0])
}

/// A number pasted with its plus and calling code (`+55 11 98765-4321`):
/// the country the code belongs to and the digits after it. `None` for text
/// that does not start with a plus, or whose code no country has.
pub fn from_paste(text: &str) -> Option<(&'static Country, String)> {
    if !text.trim_start().starts_with('+') {
        return None;
    }
    let digits = digits_only(text);
    let id = crate::util::home_region(&digits)?;
    let country = by_iso(id.as_ref())?;
    let rest = digits.strip_prefix(&country.ddi.to_string())?;
    Some((country, rest.to_owned()))
}

/// The number the backend is given: the plus, the calling code, the digits.
pub fn international(country: &Country, digits: &str) -> String {
    format!("+{}{digits}", country.ddi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_matches_the_phone_metadata() {
        for country in COUNTRIES {
            let meta = phonenumber::metadata::DATABASE
                .by_id(country.iso)
                .unwrap_or_else(|| panic!("{} is not in the phone metadata", country.iso));
            assert_eq!(meta.country_code(), country.ddi, "{}", country.iso);
            assert!(
                country.iso.parse::<phonenumber::country::Id>().is_ok(),
                "{}",
                country.iso
            );
        }
    }

    #[test]
    fn every_dialable_territory_is_in_the_table() {
        for meta in phonenumber::metadata::DATABASE.iter() {
            if meta.id() == "001" {
                continue;
            }
            assert!(by_iso(meta.id()).is_some(), "{} is missing", meta.id());
        }
    }

    #[test]
    fn rows_are_unique_and_named() {
        let mut seen = std::collections::HashSet::new();
        for country in COUNTRIES {
            assert!(seen.insert(country.iso), "{} twice", country.iso);
            assert!(!country.native.is_empty(), "{}", country.iso);
            assert!(
                !name(Locale::English, country.iso).is_empty(),
                "{}",
                country.iso
            );
        }
    }

    #[test]
    fn a_search_finds_by_ddi_name_and_native_name() {
        let isos = |query: &str| -> Vec<&str> {
            search(Locale::English, query)
                .iter()
                .map(|country| country.iso)
                .collect()
        };
        assert!(isos("55").contains(&"BR"));
        assert!(isos("+55").contains(&"BR"));
        assert!(isos("deutsch").contains(&"DE"));
        assert!(isos("germ").contains(&"DE"));
        assert!(isos("cote").contains(&"CI"));
        assert!(isos("aland").contains(&"AX"));
        assert!(isos("zzzz").is_empty());
        assert_eq!(isos("").len(), COUNTRIES.len());
    }

    #[test]
    fn digits_only_drops_everything_else() {
        assert_eq!(digits_only("(11) 98765-4321"), "11987654321");
        assert_eq!(digits_only("+55 11"), "5511");
        assert_eq!(digits_only("abc"), "");
    }

    #[test]
    fn flags_are_regional_indicators() {
        assert_eq!(flag("BR"), "\u{1F1E7}\u{1F1F7}");
    }

    #[test]
    fn a_number_is_valid_in_its_country() {
        let brazil = by_iso("BR").unwrap();
        assert!(valid(brazil, "11987654321"));
        assert!(!valid(brazil, "123"));
        assert!(!valid(brazil, ""));
        assert_eq!(international(brazil, "11987654321"), "+5511987654321");
    }

    #[test]
    fn a_pasted_international_number_picks_its_country() {
        let (country, rest) = from_paste("+55 11 98765-4321").unwrap();
        assert_eq!((country.iso, rest.as_str()), ("BR", "11987654321"));
        let (country, rest) = from_paste("+49 30 123456").unwrap();
        assert_eq!((country.iso, rest.as_str()), ("DE", "30123456"));
        assert!(from_paste("11987654321").is_none());
        assert!(from_paste("+").is_none());
    }
}
