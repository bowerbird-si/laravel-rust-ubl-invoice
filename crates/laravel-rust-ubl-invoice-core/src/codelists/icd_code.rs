//! ISO 6523 International Code Designator (ICD) scheme codes.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT): `NumNum\UBL\ICDCode`.

/// ISO 6523 International Code Designator (ICD) scheme codes.
///
/// PHP equivalent: `NumNum\UBL\ICDCode`.
#[derive(Clone, Copy, Debug)]
pub struct ICDCode;

impl ICDCode {
    /// Code `0159`. PHP equivalent: `NumNum\UBL\ICDCode::ACTALIS_OBJECT_IDENTIFIERS`.
    pub const ACTALIS_OBJECT_IDENTIFIERS: &'static str = "0159";
    /// Code `0120`. PHP equivalent: `NumNum\UBL\ICDCode::ADVANTIS`.
    pub const ADVANTIS: &'static str = "0120";
    /// Code `0027`. PHP equivalent: `NumNum\UBL\ICDCode::AERONAUTICAL_TELECOMMUNICATIONS_NETWORK_ATN`.
    pub const AERONAUTICAL_TELECOMMUNICATIONS_NETWORK_ATN: &'static str = "0027";
    /// Code `0121`. PHP equivalent: `NumNum\UBL\ICDCode::AFFABLE_SOFTWARE_DATA_INTERCHANGE_CODES`.
    pub const AFFABLE_SOFTWARE_DATA_INTERCHANGE_CODES: &'static str = "0121";
    /// Code `0051`. PHP equivalent: `NumNum\UBL\ICDCode::AGFA_DIS`.
    pub const AGFA_DIS: &'static str = "0051";
    /// Code `0019`. PHP equivalent: `NumNum\UBL\ICDCode::AIR_TRANSPORT_INDUSTRY_SERVICES`.
    pub const AIR_TRANSPORT_INDUSTRY_SERVICES: &'static str = "0019";
    /// Code `0075`. PHP equivalent: `NumNum\UBL\ICDCode::ALCANET_ALCATEL_ALSTHOM_CORPORATE_NETWORK`.
    pub const ALCANET_ALCATEL_ALSTHOM_CORPORATE_NETWORK: &'static str = "0075";
    /// Code `0029`. PHP equivalent: `NumNum\UBL\ICDCode::ALL_UNION_CLASSIFIER_ENTERPRISES_ORGANISATIONS`.
    pub const ALL_UNION_CLASSIFIER_ENTERPRISES_ORGANISATIONS: &'static str = "0029";
    /// Code `0187`. PHP equivalent: `NumNum\UBL\ICDCode::AMAZON_UNIQUE_IDENTIFICATION_SCHEME`.
    pub const AMAZON_UNIQUE_IDENTIFICATION_SCHEME: &'static str = "0187";
    /// Code `0197`. PHP equivalent: `NumNum\UBL\ICDCode::APPLIA_PI_STANDARD`.
    pub const APPLIA_PI_STANDARD: &'static str = "0197";
    /// Code `0074`. PHP equivalent: `NumNum\UBL\ICDCode::ARINC`.
    pub const ARINC: &'static str = "0074";
    /// Code `0063`. PHP equivalent: `NumNum\UBL\ICDCode::ASCOMOSINET`.
    pub const ASCOMOSINET: &'static str = "0063";
    /// Code `0084`. PHP equivalent: `NumNum\UBL\ICDCode::ATHENS_CHAMBER_OF_COMMERCE`.
    pub const ATHENS_CHAMBER_OF_COMMERCE: &'static str = "0084";
    /// Code `0079`. PHP equivalent: `NumNum\UBL\ICDCode::ATM_FORUM`.
    pub const ATM_FORUM: &'static str = "0079";
    /// Code `0157`. PHP equivalent: `NumNum\UBL\ICDCode::ATM_INTERCONNECTION_KPN_TELECOM`.
    pub const ATM_INTERCONNECTION_KPN_TELECOM: &'static str = "0157";
    /// Code `0083`. PHP equivalent: `NumNum\UBL\ICDCode::ATM_LTD_CORPORATE_NETWORK`.
    pub const ATM_LTD_CORPORATE_NETWORK: &'static str = "0083";
    /// Code `0118`. PHP equivalent: `NumNum\UBL\ICDCode::ATM_NETWORK_ZN96`.
    pub const ATM_NETWORK_ZN96: &'static str = "0118";
    /// Code `0030`. PHP equivalent: `NumNum\UBL\ICDCode::ATT_OSI_NETWORK`.
    pub const ATT_OSI_NETWORK: &'static str = "0030";
    /// Code `0049`. PHP equivalent: `NumNum\UBL\ICDCode::AUCKLAND_AREA_HEALTH`.
    pub const AUCKLAND_AREA_HEALTH: &'static str = "0049";
    /// Code `0156`. PHP equivalent: `NumNum\UBL\ICDCode::AUNA`.
    pub const AUNA: &'static str = "0156";
    /// Code `0151`. PHP equivalent: `NumNum\UBL\ICDCode::AUSTRALIAN_BUSINESS_NUMBER_ABN`.
    pub const AUSTRALIAN_BUSINESS_NUMBER_ABN: &'static str = "0151";
    /// Code `0108`. PHP equivalent: `NumNum\UBL\ICDCode::AUSTRALIAN_CHAMBERS_OF_COMMERCE`.
    pub const AUSTRALIAN_CHAMBERS_OF_COMMERCE: &'static str = "0108";
    /// Code `0038`. PHP equivalent: `NumNum\UBL\ICDCode::AUSTRALIAN_GOSIP_NETWORK`.
    pub const AUSTRALIAN_GOSIP_NETWORK: &'static str = "0038";
    /// Code `0123`. PHP equivalent: `NumNum\UBL\ICDCode::BASF_COMPANY_ATM_NETWORK`.
    pub const BASF_COMPANY_ATM_NETWORK: &'static str = "0123";
    /// Code `0122`. PHP equivalent: `NumNum\UBL\ICDCode::BB_DATA_GMBH`.
    pub const BB_DATA_GMBH: &'static str = "0122";
    /// Code `0128`. PHP equivalent: `NumNum\UBL\ICDCode::BCNR_SWISS_CLEARING_BANK_NUMBER`.
    pub const BCNR_SWISS_CLEARING_BANK_NUMBER: &'static str = "0128";
    /// Code `0087`. PHP equivalent: `NumNum\UBL\ICDCode::BELGIAN_CHAMBERS_OF_COMMERCE`.
    pub const BELGIAN_CHAMBERS_OF_COMMERCE: &'static str = "0087";
    /// Code `0003`. PHP equivalent: `NumNum\UBL\ICDCode::BELGIAN_FINANCIAL_INSTITUTIONS`.
    pub const BELGIAN_FINANCIAL_INSTITUTIONS: &'static str = "0003";
    /// Code `0109`. PHP equivalent: `NumNum\UBL\ICDCode::BELLSOUTH_ICD_AESA`.
    pub const BELLSOUTH_ICD_AESA: &'static str = "0109";
    /// Code `0110`. PHP equivalent: `NumNum\UBL\ICDCode::BELL_ATLANTIC`.
    pub const BELL_ATLANTIC: &'static str = "0110";
    /// Code `0129`. PHP equivalent: `NumNum\UBL\ICDCode::BPI_SWISS_BUSINESS_PARTNER_IDENTIFICATION`.
    pub const BPI_SWISS_BUSINESS_PARTNER_IDENTIFICATION: &'static str = "0129";
    /// Code `0089`. PHP equivalent: `NumNum\UBL\ICDCode::BRITISH_CHAMBERS_OF_COMMERCE`.
    pub const BRITISH_CHAMBERS_OF_COMMERCE: &'static str = "0089";
    /// Code `0047`. PHP equivalent: `NumNum\UBL\ICDCode::BULL_ODI_DSA_UNIX_NETWORK`.
    pub const BULL_ODI_DSA_UNIX_NETWORK: &'static str = "0047";
    /// Code `0136`. PHP equivalent: `NumNum\UBL\ICDCode::CABLE_WIRELESS_GLOBAL_ATM_END_SYSTEM_ADDRESS_PLAN`.
    pub const CABLE_WIRELESS_GLOBAL_ATM_END_SYSTEM_ADDRESS_PLAN: &'static str = "0136";
    /// Code `0162`. PHP equivalent: `NumNum\UBL\ICDCode::CEN_ISSS_OBJECT_IDENTIFIER_SCHEME`.
    pub const CEN_ISSS_OBJECT_IDENTIFIER_SCHEME: &'static str = "0162";
    /// Code `0132`. PHP equivalent: `NumNum\UBL\ICDCode::CERTICOM_OBJECT_IDENTIFIERS`.
    pub const CERTICOM_OBJECT_IDENTIFIERS: &'static str = "0132";
    /// Code `0098`. PHP equivalent: `NumNum\UBL\ICDCode::CHAMBER_OF_COMMERCE_TEL_AVIV_JAFFA`.
    pub const CHAMBER_OF_COMMERCE_TEL_AVIV_JAFFA: &'static str = "0098";
    /// Code `0114`. PHP equivalent: `NumNum\UBL\ICDCode::CHECK_POINT_SOFTWARE_TECHNOLOGIES`.
    pub const CHECK_POINT_SOFTWARE_TECHNOLOGIES: &'static str = "0114";
    /// Code `0131`. PHP equivalent: `NumNum\UBL\ICDCode::CHINA_NATIONAL_ORGANIZATION_CODE`.
    pub const CHINA_NATIONAL_ORGANIZATION_CODE: &'static str = "0131";
    /// Code `0091`. PHP equivalent: `NumNum\UBL\ICDCode::CISCO_SYSTEMS_OSI_NETWORK`.
    pub const CISCO_SYSTEMS_OSI_NETWORK: &'static str = "0091";
    /// Code `0041`. PHP equivalent: `NumNum\UBL\ICDCode::CITICORP_GLOBAL_INFORMATION_NETWORK`.
    pub const CITICORP_GLOBAL_INFORMATION_NETWORK: &'static str = "0041";
    /// Code `0205`. PHP equivalent: `NumNum\UBL\ICDCode::CODDEST`.
    pub const CODDEST: &'static str = "0205";
    /// Code `0093`. PHP equivalent: `NumNum\UBL\ICDCode::CODE_0093`.
    pub const CODE_0093: &'static str = "0093";
    /// Code `0104`. PHP equivalent: `NumNum\UBL\ICDCode::CODE_0104`.
    pub const CODE_0104: &'static str = "0104";
    /// Code `0209`. PHP equivalent: `NumNum\UBL\ICDCode::CODE_0209`.
    pub const CODE_0209: &'static str = "0209";
    /// Code `0233`. PHP equivalent: `NumNum\UBL\ICDCode::CODE_0233`.
    pub const CODE_0233: &'static str = "0233";
    /// Code `0236`. PHP equivalent: `NumNum\UBL\ICDCode::CODE_0236`.
    pub const CODE_0236: &'static str = "0236";
    /// Code `0210`. PHP equivalent: `NumNum\UBL\ICDCode::CODICE_FISCALE`.
    pub const CODICE_FISCALE: &'static str = "0210";
    /// Code `0201`. PHP equivalent: `NumNum\UBL\ICDCode::CODICE_UNIVOCO_UNITA_ORGANIZZATIVA_IPA`.
    pub const CODICE_UNIVOCO_UNITA_ORGANIZZATIVA_IPA: &'static str = "0201";
    /// Code `0017`. PHP equivalent: `NumNum\UBL\ICDCode::COMMON_LANGUAGE`.
    pub const COMMON_LANGUAGE: &'static str = "0017";
    /// Code `0153`. PHP equivalent: `NumNum\UBL\ICDCode::CONCERT_GLOBAL_NETWORK_SERVICES_ICD_AESA`.
    pub const CONCERT_GLOBAL_NETWORK_SERVICES_ICD_AESA: &'static str = "0153";
    /// Code `0237`. PHP equivalent: `NumNum\UBL\ICDCode::CPR_DANISH_PERSON_CIVIL_REGISTRATION_NUMBER`.
    pub const CPR_DANISH_PERSON_CIVIL_REGISTRATION_NUMBER: &'static str = "0237";
    /// Code `0154`. PHP equivalent: `NumNum\UBL\ICDCode::CZECH_ICO_IDENTIFICATION_NUMBER`.
    pub const CZECH_ICO_IDENTIFICATION_NUMBER: &'static str = "0154";
    /// Code `0070`. PHP equivalent: `NumNum\UBL\ICDCode::DAIMLERCHRYSLER_CORPORATE_NETWORK`.
    pub const DAIMLERCHRYSLER_CORPORATE_NETWORK: &'static str = "0070";
    /// Code `0096`. PHP equivalent: `NumNum\UBL\ICDCode::DANISH_CHAMBER_OF_COMMERCE`.
    pub const DANISH_CHAMBER_OF_COMMERCE: &'static str = "0096";
    /// Code `0059`. PHP equivalent: `NumNum\UBL\ICDCode::DANZNET`.
    pub const DANZNET: &'static str = "0059";
    /// Code `0042`. PHP equivalent: `NumNum\UBL\ICDCode::DBP_TELEKOM_OBJECT_IDENTIFIERS`.
    pub const DBP_TELEKOM_OBJECT_IDENTIFIERS: &'static str = "0042";
    /// Code `0094`. PHP equivalent: `NumNum\UBL\ICDCode::DEUTSCHER_INDUSTRIE_UND_HANDELSTAG`.
    pub const DEUTSCHER_INDUSTRIE_UND_HANDELSTAG: &'static str = "0094";
    /// Code `0145`. PHP equivalent: `NumNum\UBL\ICDCode::DGCP_ADMINISTRATIVE_ACCOUNTING_IDENTIFICATION`.
    pub const DGCP_ADMINISTRATIVE_ACCOUNTING_IDENTIFICATION: &'static str = "0145";
    /// Code `0146`. PHP equivalent: `NumNum\UBL\ICDCode::DGI_CODE`.
    pub const DGI_CODE: &'static str = "0146";
    /// Code `0024`. PHP equivalent: `NumNum\UBL\ICDCode::DIGITAL_EQUIPMENT_CORPORATION_DEC`.
    pub const DIGITAL_EQUIPMENT_CORPORATION_DEC: &'static str = "0024";
    /// Code `0184`. PHP equivalent: `NumNum\UBL\ICDCode::DIGSTORG`.
    pub const DIGSTORG: &'static str = "0184";
    /// Code `0130`. PHP equivalent: `NumNum\UBL\ICDCode::DIRECTORATES_OF_THE_EUROPEAN_COMMISSION`.
    pub const DIRECTORATES_OF_THE_EUROPEAN_COMMISSION: &'static str = "0130";
    /// Code `0144`. PHP equivalent: `NumNum\UBL\ICDCode::DODAAC`.
    pub const DODAAC: &'static str = "0144";
    /// Code `0127`. PHP equivalent: `NumNum\UBL\ICDCode::DRESDNER_BANK_CORPORATE_NETWORK`.
    pub const DRESDNER_BANK_CORPORATE_NETWORK: &'static str = "0127";
    /// Code `0060`. PHP equivalent: `NumNum\UBL\ICDCode::DUNS`.
    pub const DUNS: &'static str = "0060";
    /// Code `0106`. PHP equivalent: `NumNum\UBL\ICDCode::DUTCH_CHAMBER_OF_COMMERCE`.
    pub const DUTCH_CHAMBER_OF_COMMERCE: &'static str = "0106";
    /// Code `0088`. PHP equivalent: `NumNum\UBL\ICDCode::EAN_LOCATION_CODE`.
    pub const EAN_LOCATION_CODE: &'static str = "0088";
    /// Code `0161`. PHP equivalent: `NumNum\UBL\ICDCode::ECCMA_OPEN_TECHNICAL_DIRECTORY`.
    pub const ECCMA_OPEN_TECHNICAL_DIRECTORY: &'static str = "0161";
    /// Code `0173`. PHP equivalent: `NumNum\UBL\ICDCode::ECLASS`.
    pub const ECLASS: &'static str = "0173";
    /// Code `0203`. PHP equivalent: `NumNum\UBL\ICDCode::EDELIVERY_NETWORK_PARTICIPANT_IDENTIFIER`.
    pub const EDELIVERY_NETWORK_PARTICIPANT_IDENTIFIER: &'static str = "0203";
    /// Code `0152`. PHP equivalent: `NumNum\UBL\ICDCode::EDIRA_SCHEME_IDENTIFIER_CODE`.
    pub const EDIRA_SCHEME_IDENTIFIER_CODE: &'static str = "0152";
    /// Code `0031`. PHP equivalent: `NumNum\UBL\ICDCode::EDI_PARTNER_IDENTIFICATION_CODE`.
    pub const EDI_PARTNER_IDENTIFICATION_CODE: &'static str = "0031";
    /// Code `0143`. PHP equivalent: `NumNum\UBL\ICDCode::EINSTEINET_AG`.
    pub const EINSTEINET_AG: &'static str = "0143";
    /// Code `0015`. PHP equivalent: `NumNum\UBL\ICDCode::ELECTRONIC_DATA_INTERCHANGE`.
    pub const ELECTRONIC_DATA_INTERCHANGE: &'static str = "0015";
    /// Code `0055`. PHP equivalent: `NumNum\UBL\ICDCode::ENERGY_NET`.
    pub const ENERGY_NET: &'static str = "0055";
    /// Code `0208`. PHP equivalent: `NumNum\UBL\ICDCode::ENTERPRISE_NUMBER`.
    pub const ENTERPRISE_NUMBER: &'static str = "0208";
    /// Code `0198`. PHP equivalent: `NumNum\UBL\ICDCode::ERSTORG`.
    pub const ERSTORG: &'static str = "0198";
    /// Code `0191`. PHP equivalent: `NumNum\UBL\ICDCode::ESTONIA_COMPANY_CODE`.
    pub const ESTONIA_COMPANY_CODE: &'static str = "0191";
    /// Code `0189`. PHP equivalent: `NumNum\UBL\ICDCode::EUROPEAN_BUSINESS_IDENTIFIER_EBID`.
    pub const EUROPEAN_BUSINESS_IDENTIFIER_EBID: &'static str = "0189";
    /// Code `0012`. PHP equivalent: `NumNum\UBL\ICDCode::EUROPEAN_COMPUTER_MANUFACTURERS_ASSOCIATION`.
    pub const EUROPEAN_COMPUTER_MANUFACTURERS_ASSOCIATION: &'static str = "0012";
    /// Code `0020`. PHP equivalent: `NumNum\UBL\ICDCode::EUROPEAN_LABORATORY_FOR_PARTICLE_PHYSICS`.
    pub const EUROPEAN_LABORATORY_FOR_PARTICLE_PHYSICS: &'static str = "0020";
    /// Code `0223`. PHP equivalent: `NumNum\UBL\ICDCode::EU_BASED_COMPANY`.
    pub const EU_BASED_COMPANY: &'static str = "0223";
    /// Code `0016`. PHP equivalent: `NumNum\UBL\ICDCode::EWOS_OBJECT_IDENTIFIERS`.
    pub const EWOS_OBJECT_IDENTIFIERS: &'static str = "0016";
    /// Code `0165`. PHP equivalent: `NumNum\UBL\ICDCode::FIEIE_OBJECT_IDENTIFIERS`.
    pub const FIEIE_OBJECT_IDENTIFIERS: &'static str = "0165";
    /// Code `0212`. PHP equivalent: `NumNum\UBL\ICDCode::FINNISH_ORGANIZATION_IDENTIFIER`.
    pub const FINNISH_ORGANIZATION_IDENTIFIER: &'static str = "0212";
    /// Code `0213`. PHP equivalent: `NumNum\UBL\ICDCode::FINNISH_ORGANIZATION_VAT_IDENTIFIER`.
    pub const FINNISH_ORGANIZATION_VAT_IDENTIFIER: &'static str = "0213";
    /// Code `0050`. PHP equivalent: `NumNum\UBL\ICDCode::FIRMENICH`.
    pub const FIRMENICH: &'static str = "0050";
    /// Code `0138`. PHP equivalent: `NumNum\UBL\ICDCode::FRANCE_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN`.
    pub const FRANCE_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN: &'static str = "0138";
    /// Code `0225`. PHP equivalent: `NumNum\UBL\ICDCode::FRCTC_ELECTRONIC_ADDRESS`.
    pub const FRCTC_ELECTRONIC_ADDRESS: &'static str = "0225";
    /// Code `0226`. PHP equivalent: `NumNum\UBL\ICDCode::FRCTC_PARTICULIER`.
    pub const FRCTC_PARTICULIER: &'static str = "0226";
    /// Code `0224`. PHP equivalent: `NumNum\UBL\ICDCode::FTCTC_CODE_ROUTAGE`.
    pub const FTCTC_CODE_ROUTAGE: &'static str = "0224";
    /// Code `0097`. PHP equivalent: `NumNum\UBL\ICDCode::FTI_EDIFORUM_ITALIA`.
    pub const FTI_EDIFORUM_ITALIA: &'static str = "0097";
    /// Code `0046`. PHP equivalent: `NumNum\UBL\ICDCode::FUNLOC`.
    pub const FUNLOC: &'static str = "0046";
    /// Code `0137`. PHP equivalent: `NumNum\UBL\ICDCode::GLOBAL_AESA_SCHEME`.
    pub const GLOBAL_AESA_SCHEME: &'static str = "0137";
    /// Code `0149`. PHP equivalent: `NumNum\UBL\ICDCode::GLOBAL_BUSINESS_IDENTIFIER`.
    pub const GLOBAL_BUSINESS_IDENTIFIER: &'static str = "0149";
    /// Code `0155`. PHP equivalent: `NumNum\UBL\ICDCode::GLOBAL_CROSSING_AESA`.
    pub const GLOBAL_CROSSING_AESA: &'static str = "0155";
    /// Code `0126`. PHP equivalent: `NumNum\UBL\ICDCode::GTE_OSI_NETWORK`.
    pub const GTE_OSI_NETWORK: &'static str = "0126";
    /// Code `0160`. PHP equivalent: `NumNum\UBL\ICDCode::GTIN_GLOBAL_TRADE_ITEM_NUMBER`.
    pub const GTIN_GLOBAL_TRADE_ITEM_NUMBER: &'static str = "0160";
    /// Code `0102`. PHP equivalent: `NumNum\UBL\ICDCode::HEAG`.
    pub const HEAG: &'static str = "0102";
    /// Code `0125`. PHP equivalent: `NumNum\UBL\ICDCode::HENKEL_CORPORATE_NETWORK`.
    pub const HENKEL_CORPORATE_NETWORK: &'static str = "0125";
    /// Code `0095`. PHP equivalent: `NumNum\UBL\ICDCode::HEWLETT_PACKARD_COMPANY_INTERNAL_AM_NETWORK`.
    pub const HEWLETT_PACKARD_COMPANY_INTERNAL_AM_NETWORK: &'static str = "0095";
    /// Code `0043`. PHP equivalent: `NumNum\UBL\ICDCode::HYDRONETT`.
    pub const HYDRONETT: &'static str = "0043";
    /// Code `0073`. PHP equivalent: `NumNum\UBL\ICDCode::ICD_FORMATTED_ATM_ADDRESS`.
    pub const ICD_FORMATTED_ATM_ADDRESS: &'static str = "0073";
    /// Code `0196`. PHP equivalent: `NumNum\UBL\ICDCode::ICELANDIC_IDENTIFIER`.
    pub const ICELANDIC_IDENTIFIER: &'static str = "0196";
    /// Code `0045`. PHP equivalent: `NumNum\UBL\ICDCode::ICI_COMPANY_IDENTIFICATION_SYSTEM`.
    pub const ICI_COMPANY_IDENTIFICATION_SYSTEM: &'static str = "0045";
    /// Code `0202`. PHP equivalent: `NumNum\UBL\ICDCode::INDIRIZZO_POSTA_ELETTRONICA_CERTIFICATA`.
    pub const INDIRIZZO_POSTA_ELETTRONICA_CERTIFICATA: &'static str = "0202";
    /// Code `0134`. PHP equivalent: `NumNum\UBL\ICDCode::INFONET_SERVICES_CORPORATION`.
    pub const INFONET_SERVICES_CORPORATION: &'static str = "0134";
    /// Code `0068`. PHP equivalent: `NumNum\UBL\ICDCode::INTEL_CORPORATION_OSI`.
    pub const INTEL_CORPORATION_OSI: &'static str = "0068";
    /// Code `0081`. PHP equivalent: `NumNum\UBL\ICDCode::INTERNATIONAL_NSAP`.
    pub const INTERNATIONAL_NSAP: &'static str = "0081";
    /// Code `0028`. PHP equivalent: `NumNum\UBL\ICDCode::INTERNATIONAL_STANDARD_ISO_6523`.
    pub const INTERNATIONAL_STANDARD_ISO_6523: &'static str = "0028";
    /// Code `0090`. PHP equivalent: `NumNum\UBL\ICDCode::INTERNET_IP_ADDRESSING`.
    pub const INTERNET_IP_ADDRESSING: &'static str = "0090";
    /// Code `0124`. PHP equivalent: `NumNum\UBL\ICDCode::IOTA_IDENTIFIERS_FOR_ORGANIZATIONS`.
    pub const IOTA_IDENTIFIERS_FOR_ORGANIZATIONS: &'static str = "0124";
    /// Code `0054`. PHP equivalent: `NumNum\UBL\ICDCode::ISO6523_ICDPCR`.
    pub const ISO6523_ICDPCR: &'static str = "0054";
    /// Code `0035`. PHP equivalent: `NumNum\UBL\ICDCode::ISO_6523_ICD_BP`.
    pub const ISO_6523_ICD_BP: &'static str = "0035";
    /// Code `0112`. PHP equivalent: `NumNum\UBL\ICDCode::ISO_REGISTER_FOR_STANDARDS_PRODUCING_ORGANIZATIONS`.
    pub const ISO_REGISTER_FOR_STANDARDS_PRODUCING_ORGANIZATIONS: &'static str = "0112";
    /// Code `0148`. PHP equivalent: `NumNum\UBL\ICDCode::ITU_DATA_NETWORK_IDENTIFICATION_CODES`.
    pub const ITU_DATA_NETWORK_IDENTIFICATION_CODES: &'static str = "0148";
    /// Code `0188`. PHP equivalent: `NumNum\UBL\ICDCode::JAPAN_CORPORATE_NUMBER`.
    pub const JAPAN_CORPORATE_NUMBER: &'static str = "0188";
    /// Code `0194`. PHP equivalent: `NumNum\UBL\ICDCode::KOIOS_OPEN_TECHNICAL_DICTIONARY`.
    pub const KOIOS_OPEN_TECHNICAL_DICTIONARY: &'static str = "0194";
    /// Code `0062`. PHP equivalent: `NumNum\UBL\ICDCode::KPN_OVN`.
    pub const KPN_OVN: &'static str = "0062";
    /// Code `0200`. PHP equivalent: `NumNum\UBL\ICDCode::LEGAL_ENTITY_CODE_LITHUANIA`.
    pub const LEGAL_ENTITY_CODE_LITHUANIA: &'static str = "0200";
    /// Code `0199`. PHP equivalent: `NumNum\UBL\ICDCode::LEGAL_ENTITY_IDENTIFIER_LEI`.
    pub const LEGAL_ENTITY_IDENTIFIER_LEI: &'static str = "0199";
    /// Code `0071`. PHP equivalent: `NumNum\UBL\ICDCode::LEGO_OSI_NETWORK`.
    pub const LEGO_OSI_NETWORK: &'static str = "0071";
    /// Code `0204`. PHP equivalent: `NumNum\UBL\ICDCode::LEITWEG_ID`.
    pub const LEITWEG_ID: &'static str = "0204";
    /// Code `0008`. PHP equivalent: `NumNum\UBL\ICDCode::LE_NUMERO_NATIONAL`.
    pub const LE_NUMERO_NATIONAL: &'static str = "0008";
    /// Code `0180`. PHP equivalent: `NumNum\UBL\ICDCode::LITHUANIAN_MILITARY_PKI`.
    pub const LITHUANIAN_MILITARY_PKI: &'static str = "0180";
    /// Code `0171`. PHP equivalent: `NumNum\UBL\ICDCode::LUXEMBOURG_CP_CPS_INDEX`.
    pub const LUXEMBOURG_CP_CPS_INDEX: &'static str = "0171";
    /// Code `0037`. PHP equivalent: `NumNum\UBL\ICDCode::LY_TUNNUS`.
    pub const LY_TUNNUS: &'static str = "0037";
    /// Code `0150`. PHP equivalent: `NumNum\UBL\ICDCode::MADGE_NETWORKS_ICD_ATM_ADDRESSING`.
    pub const MADGE_NETWORKS_ICD_ATM_ADDRESSING: &'static str = "0150";
    /// Code `0119`. PHP equivalent: `NumNum\UBL\ICDCode::MCI_OSI_NETWORK`.
    pub const MCI_OSI_NETWORK: &'static str = "0119";
    /// Code `0222`. PHP equivalent: `NumNum\UBL\ICDCode::METADATA_REGISTRY_SUPPORT`.
    pub const METADATA_REGISTRY_SUPPORT: &'static str = "0222";
    /// Code `0053`. PHP equivalent: `NumNum\UBL\ICDCode::MIGROS_NETWORK_M_NETOPZ`.
    pub const MIGROS_NETWORK_M_NETOPZ: &'static str = "0053";
    /// Code `0078`. PHP equivalent: `NumNum\UBL\ICDCode::MITEL_TERMINAL_SWITCHING_EQUIPMENT`.
    pub const MITEL_TERMINAL_SWITCHING_EQUIPMENT: &'static str = "0078";
    /// Code `0230`. PHP equivalent: `NumNum\UBL\ICDCode::NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA`.
    pub const NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA: &'static str = "0230";
    /// Code `0141`. PHP equivalent: `NumNum\UBL\ICDCode::NATO_COMMERCIAL_AND_GOV_ENTITY_SYSTEM`.
    pub const NATO_COMMERCIAL_AND_GOV_ENTITY_SYSTEM: &'static str = "0141";
    /// Code `0026`. PHP equivalent: `NumNum\UBL\ICDCode::NATO_ISO_6523_ICDE`.
    pub const NATO_ISO_6523_ICDE: &'static str = "0026";
    /// Code `0072`. PHP equivalent: `NumNum\UBL\ICDCode::NAVISTAR_OSI_NETWORK`.
    pub const NAVISTAR_OSI_NETWORK: &'static str = "0072";
    /// Code `0004`. PHP equivalent: `NumNum\UBL\ICDCode::NBS_OSI_NETWORK`.
    pub const NBS_OSI_NETWORK: &'static str = "0004";
    /// Code `0217`. PHP equivalent: `NumNum\UBL\ICDCode::NETHERLANDS_CHAMBER_OF_COMMERCE_ESTABLISHMENT_NUMBER`.
    pub const NETHERLANDS_CHAMBER_OF_COMMERCE_ESTABLISHMENT_NUMBER: &'static str = "0217";
    /// Code `0215`. PHP equivalent: `NumNum\UBL\ICDCode::NET_SERVICE_ID`.
    pub const NET_SERVICE_ID: &'static str = "0215";
    /// Code `0014`. PHP equivalent: `NumNum\UBL\ICDCode::NIST_OSI_IMPLEMENTERS_WORKSHOP`.
    pub const NIST_OSI_IMPLEMENTERS_WORKSHOP: &'static str = "0014";
    /// Code `0232`. PHP equivalent: `NumNum\UBL\ICDCode::NOBB_PRODUCT_NUMBER`.
    pub const NOBB_PRODUCT_NUMBER: &'static str = "0232";
    /// Code `0056`. PHP equivalent: `NumNum\UBL\ICDCode::NOKIA_OBJECT_IDENTIFIERS_NOI`.
    pub const NOKIA_OBJECT_IDENTIFIERS_NOI: &'static str = "0056";
    /// Code `0227`. PHP equivalent: `NumNum\UBL\ICDCode::NON_EU_BASED_COMPANY`.
    pub const NON_EU_BASED_COMPANY: &'static str = "0227";
    /// Code `0023`. PHP equivalent: `NumNum\UBL\ICDCode::NORDUNET`.
    pub const NORDUNET: &'static str = "0023";
    /// Code `0192`. PHP equivalent: `NumNum\UBL\ICDCode::NORWAY_ORGANISASJONSNUMMER`.
    pub const NORWAY_ORGANISASJONSNUMMER: &'static str = "0192";
    /// Code `0082`. PHP equivalent: `NumNum\UBL\ICDCode::NORWEGIAN_TELECOMMUNICATIONS_AUTHORITY`.
    pub const NORWEGIAN_TELECOMMUNICATIONS_AUTHORITY: &'static str = "0082";
    /// Code `0111`. PHP equivalent: `NumNum\UBL\ICDCode::OBJECT_IDENTIFIERS_IEEE`.
    pub const OBJECT_IDENTIFIERS_IEEE: &'static str = "0111";
    /// Code `0177`. PHP equivalent: `NumNum\UBL\ICDCode::ODETTE_INTERNATIONAL`.
    pub const ODETTE_INTERNATIONAL: &'static str = "0177";
    /// Code `0190`. PHP equivalent: `NumNum\UBL\ICDCode::ORGANISATIE_IDENTIFICATIE_NUMMER_OIN`.
    pub const ORGANISATIE_IDENTIFICATIE_NUMMER_OIN: &'static str = "0190";
    /// Code `0007`. PHP equivalent: `NumNum\UBL\ICDCode::ORGANISATIONSNUMMER`.
    pub const ORGANISATIONSNUMMER: &'static str = "0007";
    /// Code `0010`. PHP equivalent: `NumNum\UBL\ICDCode::ORGANIZATIONAL_IDENTIFIERS`.
    pub const ORGANIZATIONAL_IDENTIFIERS: &'static str = "0010";
    /// Code `0113`. PHP equivalent: `NumNum\UBL\ICDCode::ORIGINNET`.
    pub const ORIGINNET: &'static str = "0113";
    /// Code `0022`. PHP equivalent: `NumNum\UBL\ICDCode::OSF_DISTRIBUTED_COMPUTING_OBJECT_IDENTIFICATION`.
    pub const OSF_DISTRIBUTED_COMPUTING_OBJECT_IDENTIFICATION: &'static str = "0022";
    /// Code `0048`. PHP equivalent: `NumNum\UBL\ICDCode::OSINZ`.
    pub const OSINZ: &'static str = "0048";
    /// Code `0011`. PHP equivalent: `NumNum\UBL\ICDCode::OSI_AMATEUR_RADIO_ORGANIZATIONS`.
    pub const OSI_AMATEUR_RADIO_ORGANIZATIONS: &'static str = "0011";
    /// Code `0025`. PHP equivalent: `NumNum\UBL\ICDCode::OSI_ASIA_OCEANIA_WORKSHOP`.
    pub const OSI_ASIA_OCEANIA_WORKSHOP: &'static str = "0025";
    /// Code `0216`. PHP equivalent: `NumNum\UBL\ICDCode::OVTCODE`.
    pub const OVTCODE: &'static str = "0216";
    /// Code `0039`. PHP equivalent: `NumNum\UBL\ICDCode::OZ_DOD_OSI_NETWORK`.
    pub const OZ_DOD_OSI_NETWORK: &'static str = "0039";
    /// Code `0115`. PHP equivalent: `NumNum\UBL\ICDCode::PACIFIC_BELL_DATA_COMMUNICATIONS_NETWORK`.
    pub const PACIFIC_BELL_DATA_COMMUNICATIONS_NETWORK: &'static str = "0115";
    /// Code `0176`. PHP equivalent: `NumNum\UBL\ICDCode::PARADINE_GMBH`.
    pub const PARADINE_GMBH: &'static str = "0176";
    /// Code `0211`. PHP equivalent: `NumNum\UBL\ICDCode::PARTITA_IVA`.
    pub const PARTITA_IVA: &'static str = "0211";
    /// Code `0179`. PHP equivalent: `NumNum\UBL\ICDCode::PENANGO_OBJECT_IDENTIFIERS`.
    pub const PENANGO_OBJECT_IDENTIFIERS: &'static str = "0179";
    /// Code `0185`. PHP equivalent: `NumNum\UBL\ICDCode::PERCEVAL_OBJECT_CODE`.
    pub const PERCEVAL_OBJECT_CODE: &'static str = "0185";
    /// Code `0207`. PHP equivalent: `NumNum\UBL\ICDCode::PILOG_ONTOLOGY_CODIFICATION_IDENTIFIER_POCI`.
    pub const PILOG_ONTOLOGY_CODIFICATION_IDENTIFIER_POCI: &'static str = "0207";
    /// Code `0100`. PHP equivalent: `NumNum\UBL\ICDCode::PNG_ICD_SCHEME`.
    pub const PNG_ICD_SCHEME: &'static str = "0100";
    /// Code `0105`. PHP equivalent: `NumNum\UBL\ICDCode::PORTUGUESE_CHAMBER_OF_COMMERCE`.
    pub const PORTUGUESE_CHAMBER_OF_COMMERCE: &'static str = "0105";
    /// Code `0238`. PHP equivalent: `NumNum\UBL\ICDCode::PPF_PDP_EINVOICING_PLATFORM_FRANCE`.
    pub const PPF_PDP_EINVOICING_PLATFORM_FRANCE: &'static str = "0238";
    /// Code `0167`. PHP equivalent: `NumNum\UBL\ICDCode::PRIORITY_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN`.
    pub const PRIORITY_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN: &'static str = "0167";
    /// Code `0172`. PHP equivalent: `NumNum\UBL\ICDCode::PROLIST`.
    pub const PROLIST: &'static str = "0172";
    /// Code `0116`. PHP equivalent: `NumNum\UBL\ICDCode::PSS_OBJECT_IDENTIFIERS`.
    pub const PSS_OBJECT_IDENTIFIERS: &'static str = "0116";
    /// Code `0221`. PHP equivalent: `NumNum\UBL\ICDCode::QUALIFIED_INVOICE_ISSUER_NUMBER_JAPAN`.
    pub const QUALIFIED_INVOICE_ISSUER_NUMBER_JAPAN: &'static str = "0221";
    /// Code `0220`. PHP equivalent: `NumNum\UBL\ICDCode::REGISTER_OF_NATURAL_PERSONS_LATVIA`.
    pub const REGISTER_OF_NATURAL_PERSONS_LATVIA: &'static str = "0220";
    /// Code `0206`. PHP equivalent: `NumNum\UBL\ICDCode::REGISTRE_DU_COMMERCE_ET_DE_L_INDUSTRIE_RCI`.
    pub const REGISTRE_DU_COMMERCE_ET_DE_L_INDUSTRIE_RCI: &'static str = "0206";
    /// Code `0034`. PHP equivalent: `NumNum\UBL\ICDCode::REUTER_OPEN_ADDRESS_STANDARD`.
    pub const REUTER_OPEN_ADDRESS_STANDARD: &'static str = "0034";
    /// Code `0228`. PHP equivalent: `NumNum\UBL\ICDCode::RIDET`.
    pub const RIDET: &'static str = "0228";
    /// Code `0066`. PHP equivalent: `NumNum\UBL\ICDCode::ROCHE_CORPORATE_NETWORK`.
    pub const ROCHE_CORPORATE_NETWORK: &'static str = "0066";
    /// Code `0178`. PHP equivalent: `NumNum\UBL\ICDCode::ROUTE1_MOBINET`.
    pub const ROUTE1_MOBINET: &'static str = "0178";
    /// Code `0057`. PHP equivalent: `NumNum\UBL\ICDCode::SAINT_GOBAIN`.
    pub const SAINT_GOBAIN: &'static str = "0057";
    /// Code `0139`. PHP equivalent: `NumNum\UBL\ICDCode::SAVVIS_COMMUNICATIONS_AESA`.
    pub const SAVVIS_COMMUNICATIONS_AESA: &'static str = "0139";
    /// Code `0142`. PHP equivalent: `NumNum\UBL\ICDCode::SECETI_OBJECT_IDENTIFIERS`.
    pub const SECETI_OBJECT_IDENTIFIERS: &'static str = "0142";
    /// Code `0033`. PHP equivalent: `NumNum\UBL\ICDCode::SGW_OSI_INTERNETWORK`.
    pub const SGW_OSI_INTERNETWORK: &'static str = "0033";
    /// Code `0135`. PHP equivalent: `NumNum\UBL\ICDCode::SIA_OBJECT_IDENTIFIERS`.
    pub const SIA_OBJECT_IDENTIFIERS: &'static str = "0135";
    /// Code `0175`. PHP equivalent: `NumNum\UBL\ICDCode::SIEMENS_AG`.
    pub const SIEMENS_AG: &'static str = "0175";
    /// Code `0058`. PHP equivalent: `NumNum\UBL\ICDCode::SIEMENS_CORPORATE_NETWORK`.
    pub const SIEMENS_CORPORATE_NETWORK: &'static str = "0058";
    /// Code `0099`. PHP equivalent: `NumNum\UBL\ICDCode::SIEMENS_SUPERVISORY_SYSTEMS_NETWORK`.
    pub const SIEMENS_SUPERVISORY_SYSTEMS_NETWORK: &'static str = "0099";
    /// Code `0195`. PHP equivalent: `NumNum\UBL\ICDCode::SINGAPORE_NATIONWIDE_EINVOICE_FRAMEWORK`.
    pub const SINGAPORE_NATIONWIDE_EINVOICE_FRAMEWORK: &'static str = "0195";
    /// Code `0231`. PHP equivalent: `NumNum\UBL\ICDCode::SINGLE_TAXABLE_COMPANY_FRANCE`.
    pub const SINGLE_TAXABLE_COMPANY_FRANCE: &'static str = "0231";
    /// Code `0002`. PHP equivalent: `NumNum\UBL\ICDCode::SIRENE`.
    pub const SIRENE: &'static str = "0002";
    /// Code `0009`. PHP equivalent: `NumNum\UBL\ICDCode::SIRET_CODE`.
    pub const SIRET_CODE: &'static str = "0009";
    /// Code `0076`. PHP equivalent: `NumNum\UBL\ICDCode::SISTEMA_ITALIANO_UNINFO`.
    pub const SISTEMA_ITALIANO_UNINFO: &'static str = "0076";
    /// Code `0077`. PHP equivalent: `NumNum\UBL\ICDCode::SISTEMA_ITALIANO_UNINFO_NETWORK`.
    pub const SISTEMA_ITALIANO_UNINFO_NETWORK: &'static str = "0077";
    /// Code `0069`. PHP equivalent: `NumNum\UBL\ICDCode::SITA_OBJECT_IDENTIFIER_TREE`.
    pub const SITA_OBJECT_IDENTIFIER_TREE: &'static str = "0069";
    /// Code `0158`. PHP equivalent: `NumNum\UBL\ICDCode::SLOVAK_ICO_IDENTIFICATION_NUMBER`.
    pub const SLOVAK_ICO_IDENTIFICATION_NUMBER: &'static str = "0158";
    /// Code `0052`. PHP equivalent: `NumNum\UBL\ICDCode::SMPTE`.
    pub const SMPTE: &'static str = "0052";
    /// Code `0018`. PHP equivalent: `NumNum\UBL\ICDCode::SNA_OSI_NETWORK`.
    pub const SNA_OSI_NETWORK: &'static str = "0018";
    /// Code `0021`. PHP equivalent: `NumNum\UBL\ICDCode::SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION`.
    pub const SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION: &'static str = "0021";
    /// Code `0061`. PHP equivalent: `NumNum\UBL\ICDCode::SOFFEX_OSI`.
    pub const SOFFEX_OSI: &'static str = "0061";
    /// Code `0065`. PHP equivalent: `NumNum\UBL\ICDCode::SOLVAY_OSI_CODING`.
    pub const SOLVAY_OSI_CODING: &'static str = "0065";
    /// Code `0101`. PHP equivalent: `NumNum\UBL\ICDCode::SOUTH_AFRICAN_CODE_ALLOCATION`.
    pub const SOUTH_AFRICAN_CODE_ALLOCATION: &'static str = "0101";
    /// Code `0147`. PHP equivalent: `NumNum\UBL\ICDCode::STANDARD_COMPANY_CODE`.
    pub const STANDARD_COMPANY_CODE: &'static str = "0147";
    /// Code `0117`. PHP equivalent: `NumNum\UBL\ICDCode::STENTOR_ICD_CODING_SYSTEM`.
    pub const STENTOR_ICD_CODING_SYSTEM: &'static str = "0117";
    /// Code `0174`. PHP equivalent: `NumNum\UBL\ICDCode::STEPNEXUS`.
    pub const STEPNEXUS: &'static str = "0174";
    /// Code `0107`. PHP equivalent: `NumNum\UBL\ICDCode::SWEDISH_CHAMBERS_OF_COMMERCE`.
    pub const SWEDISH_CHAMBERS_OF_COMMERCE: &'static str = "0107";
    /// Code `0166`. PHP equivalent: `NumNum\UBL\ICDCode::SWISSGUIDE_IDENTIFIER_SCHEME`.
    pub const SWISSGUIDE_IDENTIFIER_SCHEME: &'static str = "0166";
    /// Code `0085`. PHP equivalent: `NumNum\UBL\ICDCode::SWISS_CHAMBERS_OF_COMMERCE`.
    pub const SWISS_CHAMBERS_OF_COMMERCE: &'static str = "0085";
    /// Code `0169`. PHP equivalent: `NumNum\UBL\ICDCode::SWISS_FEDERAL_BUSINESS_IDENTIFICATION_NUMBER`.
    pub const SWISS_FEDERAL_BUSINESS_IDENTIFICATION_NUMBER: &'static str = "0169";
    /// Code `0183`. PHP equivalent: `NumNum\UBL\ICDCode::SWISS_UNIQUE_BUSINESS_IDENTIFICATION_NUMBER`.
    pub const SWISS_UNIQUE_BUSINESS_IDENTIFICATION_NUMBER: &'static str = "0183";
    /// Code `0229`. PHP equivalent: `NumNum\UBL\ICDCode::TAHITI`.
    pub const TAHITI: &'static str = "0229";
    /// Code `0219`. PHP equivalent: `NumNum\UBL\ICDCode::TAXPAYER_REGISTRATION_CODE_LATVIA`.
    pub const TAXPAYER_REGISTRATION_CODE_LATVIA: &'static str = "0219";
    /// Code `0133`. PHP equivalent: `NumNum\UBL\ICDCode::TC68_OID`.
    pub const TC68_OID: &'static str = "0133";
    /// Code `0170`. PHP equivalent: `NumNum\UBL\ICDCode::TEIKOKU_COMPANY_CODE`.
    pub const TEIKOKU_COMPANY_CODE: &'static str = "0170";
    /// Code `0032`. PHP equivalent: `NumNum\UBL\ICDCode::TELECOM_AUSTRALIA`.
    pub const TELECOM_AUSTRALIA: &'static str = "0032";
    /// Code `0036`. PHP equivalent: `NumNum\UBL\ICDCode::TELETRUST_OBJECT_IDENTIFIERS`.
    pub const TELETRUST_OBJECT_IDENTIFIERS: &'static str = "0036";
    /// Code `0164`. PHP equivalent: `NumNum\UBL\ICDCode::TELUS_CORPORATION`.
    pub const TELUS_CORPORATION: &'static str = "0164";
    /// Code `0044`. PHP equivalent: `NumNum\UBL\ICDCode::THAI_INDUSTRIAL_STANDARDS_INSTITUTE_TISI`.
    pub const THAI_INDUSTRIAL_STANDARDS_INSTITUTE_TISI: &'static str = "0044";
    /// Code `0234`. PHP equivalent: `NumNum\UBL\ICDCode::TOIMITUSOSOITE_ID`.
    pub const TOIMITUSOSOITE_ID: &'static str = "0234";
    /// Code `0140`. PHP equivalent: `NumNum\UBL\ICDCode::TOSHIBA_TOPAS_CODE`.
    pub const TOSHIBA_TOPAS_CODE: &'static str = "0140";
    /// Code `0214`. PHP equivalent: `NumNum\UBL\ICDCode::TRADEPLACE_TRADEPI_STANDARD`.
    pub const TRADEPLACE_TRADEPI_STANDARD: &'static str = "0214";
    /// Code `0186`. PHP equivalent: `NumNum\UBL\ICDCode::TRUSTPOINT_OBJECT_IDENTIFIERS`.
    pub const TRUSTPOINT_OBJECT_IDENTIFIERS: &'static str = "0186";
    /// Code `0235`. PHP equivalent: `NumNum\UBL\ICDCode::UAE_TAX_IDENTIFICATION_NUMBER`.
    pub const UAE_TAX_IDENTIFICATION_NUMBER: &'static str = "0235";
    /// Code `0193`. PHP equivalent: `NumNum\UBL\ICDCode::UBL_BE_PARTY_IDENTIFIER`.
    pub const UBL_BE_PARTY_IDENTIFIER: &'static str = "0193";
    /// Code `0080`. PHP equivalent: `NumNum\UBL\ICDCode::UK_NATIONAL_HEALTH_SERVICE_SCHEME`.
    pub const UK_NATIONAL_HEALTH_SERVICE_SCHEME: &'static str = "0080";
    /// Code `0218`. PHP equivalent: `NumNum\UBL\ICDCode::UNIFIED_REGISTRATION_NUMBER_LATVIA`.
    pub const UNIFIED_REGISTRATION_NUMBER_LATVIA: &'static str = "0218";
    /// Code `0040`. PHP equivalent: `NumNum\UBL\ICDCode::UNILEVER_GROUP_COMPANIES`.
    pub const UNILEVER_GROUP_COMPANIES: &'static str = "0040";
    /// Code `0006`. PHP equivalent: `NumNum\UBL\ICDCode::USA_DOD_OSI_NETWORK`.
    pub const USA_DOD_OSI_NETWORK: &'static str = "0006";
    /// Code `0005`. PHP equivalent: `NumNum\UBL\ICDCode::USA_FED_GOV_OSI_NETWORK`.
    pub const USA_FED_GOV_OSI_NETWORK: &'static str = "0005";
    /// Code `0086`. PHP equivalent: `NumNum\UBL\ICDCode::USCIB`.
    pub const USCIB: &'static str = "0086";
    /// Code `0163`. PHP equivalent: `NumNum\UBL\ICDCode::US_EPA_FACILITY_IDENTIFIER`.
    pub const US_EPA_FACILITY_IDENTIFIER: &'static str = "0163";
    /// Code `0064`. PHP equivalent: `NumNum\UBL\ICDCode::UTC_UNIFORME_TRANSPORT_CODE`.
    pub const UTC_UNIFORME_TRANSPORT_CODE: &'static str = "0064";
    /// Code `0168`. PHP equivalent: `NumNum\UBL\ICDCode::VODAFONE_IRELAND_OSI_ADDRESSING`.
    pub const VODAFONE_IRELAND_OSI_ADDRESSING: &'static str = "0168";
    /// Code `0013`. PHP equivalent: `NumNum\UBL\ICDCode::VSA_FTP_CODE`.
    pub const VSA_FTP_CODE: &'static str = "0013";
    /// Code `0067`. PHP equivalent: `NumNum\UBL\ICDCode::ZELLWEGEROSINET`.
    pub const ZELLWEGEROSINET: &'static str = "0067";

    /// All constants defined on [`ICDCode`] as `(php_name, value)` pairs.
    pub const ALL: &'static [(&'static str, &'static str)] = &[
        ("ACTALIS_OBJECT_IDENTIFIERS", Self::ACTALIS_OBJECT_IDENTIFIERS),
        ("ADVANTIS", Self::ADVANTIS),
        (
            "AERONAUTICAL_TELECOMMUNICATIONS_NETWORK_ATN",
            Self::AERONAUTICAL_TELECOMMUNICATIONS_NETWORK_ATN,
        ),
        (
            "AFFABLE_SOFTWARE_DATA_INTERCHANGE_CODES",
            Self::AFFABLE_SOFTWARE_DATA_INTERCHANGE_CODES,
        ),
        ("AGFA_DIS", Self::AGFA_DIS),
        (
            "AIR_TRANSPORT_INDUSTRY_SERVICES",
            Self::AIR_TRANSPORT_INDUSTRY_SERVICES,
        ),
        (
            "ALCANET_ALCATEL_ALSTHOM_CORPORATE_NETWORK",
            Self::ALCANET_ALCATEL_ALSTHOM_CORPORATE_NETWORK,
        ),
        (
            "ALL_UNION_CLASSIFIER_ENTERPRISES_ORGANISATIONS",
            Self::ALL_UNION_CLASSIFIER_ENTERPRISES_ORGANISATIONS,
        ),
        (
            "AMAZON_UNIQUE_IDENTIFICATION_SCHEME",
            Self::AMAZON_UNIQUE_IDENTIFICATION_SCHEME,
        ),
        ("APPLIA_PI_STANDARD", Self::APPLIA_PI_STANDARD),
        ("ARINC", Self::ARINC),
        ("ASCOMOSINET", Self::ASCOMOSINET),
        ("ATHENS_CHAMBER_OF_COMMERCE", Self::ATHENS_CHAMBER_OF_COMMERCE),
        ("ATM_FORUM", Self::ATM_FORUM),
        (
            "ATM_INTERCONNECTION_KPN_TELECOM",
            Self::ATM_INTERCONNECTION_KPN_TELECOM,
        ),
        ("ATM_LTD_CORPORATE_NETWORK", Self::ATM_LTD_CORPORATE_NETWORK),
        ("ATM_NETWORK_ZN96", Self::ATM_NETWORK_ZN96),
        ("ATT_OSI_NETWORK", Self::ATT_OSI_NETWORK),
        ("AUCKLAND_AREA_HEALTH", Self::AUCKLAND_AREA_HEALTH),
        ("AUNA", Self::AUNA),
        (
            "AUSTRALIAN_BUSINESS_NUMBER_ABN",
            Self::AUSTRALIAN_BUSINESS_NUMBER_ABN,
        ),
        (
            "AUSTRALIAN_CHAMBERS_OF_COMMERCE",
            Self::AUSTRALIAN_CHAMBERS_OF_COMMERCE,
        ),
        ("AUSTRALIAN_GOSIP_NETWORK", Self::AUSTRALIAN_GOSIP_NETWORK),
        ("BASF_COMPANY_ATM_NETWORK", Self::BASF_COMPANY_ATM_NETWORK),
        ("BB_DATA_GMBH", Self::BB_DATA_GMBH),
        (
            "BCNR_SWISS_CLEARING_BANK_NUMBER",
            Self::BCNR_SWISS_CLEARING_BANK_NUMBER,
        ),
        ("BELGIAN_CHAMBERS_OF_COMMERCE", Self::BELGIAN_CHAMBERS_OF_COMMERCE),
        (
            "BELGIAN_FINANCIAL_INSTITUTIONS",
            Self::BELGIAN_FINANCIAL_INSTITUTIONS,
        ),
        ("BELLSOUTH_ICD_AESA", Self::BELLSOUTH_ICD_AESA),
        ("BELL_ATLANTIC", Self::BELL_ATLANTIC),
        (
            "BPI_SWISS_BUSINESS_PARTNER_IDENTIFICATION",
            Self::BPI_SWISS_BUSINESS_PARTNER_IDENTIFICATION,
        ),
        ("BRITISH_CHAMBERS_OF_COMMERCE", Self::BRITISH_CHAMBERS_OF_COMMERCE),
        ("BULL_ODI_DSA_UNIX_NETWORK", Self::BULL_ODI_DSA_UNIX_NETWORK),
        (
            "CABLE_WIRELESS_GLOBAL_ATM_END_SYSTEM_ADDRESS_PLAN",
            Self::CABLE_WIRELESS_GLOBAL_ATM_END_SYSTEM_ADDRESS_PLAN,
        ),
        (
            "CEN_ISSS_OBJECT_IDENTIFIER_SCHEME",
            Self::CEN_ISSS_OBJECT_IDENTIFIER_SCHEME,
        ),
        ("CERTICOM_OBJECT_IDENTIFIERS", Self::CERTICOM_OBJECT_IDENTIFIERS),
        (
            "CHAMBER_OF_COMMERCE_TEL_AVIV_JAFFA",
            Self::CHAMBER_OF_COMMERCE_TEL_AVIV_JAFFA,
        ),
        (
            "CHECK_POINT_SOFTWARE_TECHNOLOGIES",
            Self::CHECK_POINT_SOFTWARE_TECHNOLOGIES,
        ),
        (
            "CHINA_NATIONAL_ORGANIZATION_CODE",
            Self::CHINA_NATIONAL_ORGANIZATION_CODE,
        ),
        ("CISCO_SYSTEMS_OSI_NETWORK", Self::CISCO_SYSTEMS_OSI_NETWORK),
        (
            "CITICORP_GLOBAL_INFORMATION_NETWORK",
            Self::CITICORP_GLOBAL_INFORMATION_NETWORK,
        ),
        ("CODDEST", Self::CODDEST),
        ("CODE_0093", Self::CODE_0093),
        ("CODE_0104", Self::CODE_0104),
        ("CODE_0209", Self::CODE_0209),
        ("CODE_0233", Self::CODE_0233),
        ("CODE_0236", Self::CODE_0236),
        ("CODICE_FISCALE", Self::CODICE_FISCALE),
        (
            "CODICE_UNIVOCO_UNITA_ORGANIZZATIVA_IPA",
            Self::CODICE_UNIVOCO_UNITA_ORGANIZZATIVA_IPA,
        ),
        ("COMMON_LANGUAGE", Self::COMMON_LANGUAGE),
        (
            "CONCERT_GLOBAL_NETWORK_SERVICES_ICD_AESA",
            Self::CONCERT_GLOBAL_NETWORK_SERVICES_ICD_AESA,
        ),
        (
            "CPR_DANISH_PERSON_CIVIL_REGISTRATION_NUMBER",
            Self::CPR_DANISH_PERSON_CIVIL_REGISTRATION_NUMBER,
        ),
        (
            "CZECH_ICO_IDENTIFICATION_NUMBER",
            Self::CZECH_ICO_IDENTIFICATION_NUMBER,
        ),
        (
            "DAIMLERCHRYSLER_CORPORATE_NETWORK",
            Self::DAIMLERCHRYSLER_CORPORATE_NETWORK,
        ),
        ("DANISH_CHAMBER_OF_COMMERCE", Self::DANISH_CHAMBER_OF_COMMERCE),
        ("DANZNET", Self::DANZNET),
        (
            "DBP_TELEKOM_OBJECT_IDENTIFIERS",
            Self::DBP_TELEKOM_OBJECT_IDENTIFIERS,
        ),
        (
            "DEUTSCHER_INDUSTRIE_UND_HANDELSTAG",
            Self::DEUTSCHER_INDUSTRIE_UND_HANDELSTAG,
        ),
        (
            "DGCP_ADMINISTRATIVE_ACCOUNTING_IDENTIFICATION",
            Self::DGCP_ADMINISTRATIVE_ACCOUNTING_IDENTIFICATION,
        ),
        ("DGI_CODE", Self::DGI_CODE),
        (
            "DIGITAL_EQUIPMENT_CORPORATION_DEC",
            Self::DIGITAL_EQUIPMENT_CORPORATION_DEC,
        ),
        ("DIGSTORG", Self::DIGSTORG),
        (
            "DIRECTORATES_OF_THE_EUROPEAN_COMMISSION",
            Self::DIRECTORATES_OF_THE_EUROPEAN_COMMISSION,
        ),
        ("DODAAC", Self::DODAAC),
        (
            "DRESDNER_BANK_CORPORATE_NETWORK",
            Self::DRESDNER_BANK_CORPORATE_NETWORK,
        ),
        ("DUNS", Self::DUNS),
        ("DUTCH_CHAMBER_OF_COMMERCE", Self::DUTCH_CHAMBER_OF_COMMERCE),
        ("EAN_LOCATION_CODE", Self::EAN_LOCATION_CODE),
        (
            "ECCMA_OPEN_TECHNICAL_DIRECTORY",
            Self::ECCMA_OPEN_TECHNICAL_DIRECTORY,
        ),
        ("ECLASS", Self::ECLASS),
        (
            "EDELIVERY_NETWORK_PARTICIPANT_IDENTIFIER",
            Self::EDELIVERY_NETWORK_PARTICIPANT_IDENTIFIER,
        ),
        ("EDIRA_SCHEME_IDENTIFIER_CODE", Self::EDIRA_SCHEME_IDENTIFIER_CODE),
        (
            "EDI_PARTNER_IDENTIFICATION_CODE",
            Self::EDI_PARTNER_IDENTIFICATION_CODE,
        ),
        ("EINSTEINET_AG", Self::EINSTEINET_AG),
        ("ELECTRONIC_DATA_INTERCHANGE", Self::ELECTRONIC_DATA_INTERCHANGE),
        ("ENERGY_NET", Self::ENERGY_NET),
        ("ENTERPRISE_NUMBER", Self::ENTERPRISE_NUMBER),
        ("ERSTORG", Self::ERSTORG),
        ("ESTONIA_COMPANY_CODE", Self::ESTONIA_COMPANY_CODE),
        (
            "EUROPEAN_BUSINESS_IDENTIFIER_EBID",
            Self::EUROPEAN_BUSINESS_IDENTIFIER_EBID,
        ),
        (
            "EUROPEAN_COMPUTER_MANUFACTURERS_ASSOCIATION",
            Self::EUROPEAN_COMPUTER_MANUFACTURERS_ASSOCIATION,
        ),
        (
            "EUROPEAN_LABORATORY_FOR_PARTICLE_PHYSICS",
            Self::EUROPEAN_LABORATORY_FOR_PARTICLE_PHYSICS,
        ),
        ("EU_BASED_COMPANY", Self::EU_BASED_COMPANY),
        ("EWOS_OBJECT_IDENTIFIERS", Self::EWOS_OBJECT_IDENTIFIERS),
        ("FIEIE_OBJECT_IDENTIFIERS", Self::FIEIE_OBJECT_IDENTIFIERS),
        (
            "FINNISH_ORGANIZATION_IDENTIFIER",
            Self::FINNISH_ORGANIZATION_IDENTIFIER,
        ),
        (
            "FINNISH_ORGANIZATION_VAT_IDENTIFIER",
            Self::FINNISH_ORGANIZATION_VAT_IDENTIFIER,
        ),
        ("FIRMENICH", Self::FIRMENICH),
        (
            "FRANCE_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN",
            Self::FRANCE_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN,
        ),
        ("FRCTC_ELECTRONIC_ADDRESS", Self::FRCTC_ELECTRONIC_ADDRESS),
        ("FRCTC_PARTICULIER", Self::FRCTC_PARTICULIER),
        ("FTCTC_CODE_ROUTAGE", Self::FTCTC_CODE_ROUTAGE),
        ("FTI_EDIFORUM_ITALIA", Self::FTI_EDIFORUM_ITALIA),
        ("FUNLOC", Self::FUNLOC),
        ("GLOBAL_AESA_SCHEME", Self::GLOBAL_AESA_SCHEME),
        ("GLOBAL_BUSINESS_IDENTIFIER", Self::GLOBAL_BUSINESS_IDENTIFIER),
        ("GLOBAL_CROSSING_AESA", Self::GLOBAL_CROSSING_AESA),
        ("GTE_OSI_NETWORK", Self::GTE_OSI_NETWORK),
        (
            "GTIN_GLOBAL_TRADE_ITEM_NUMBER",
            Self::GTIN_GLOBAL_TRADE_ITEM_NUMBER,
        ),
        ("HEAG", Self::HEAG),
        ("HENKEL_CORPORATE_NETWORK", Self::HENKEL_CORPORATE_NETWORK),
        (
            "HEWLETT_PACKARD_COMPANY_INTERNAL_AM_NETWORK",
            Self::HEWLETT_PACKARD_COMPANY_INTERNAL_AM_NETWORK,
        ),
        ("HYDRONETT", Self::HYDRONETT),
        ("ICD_FORMATTED_ATM_ADDRESS", Self::ICD_FORMATTED_ATM_ADDRESS),
        ("ICELANDIC_IDENTIFIER", Self::ICELANDIC_IDENTIFIER),
        (
            "ICI_COMPANY_IDENTIFICATION_SYSTEM",
            Self::ICI_COMPANY_IDENTIFICATION_SYSTEM,
        ),
        (
            "INDIRIZZO_POSTA_ELETTRONICA_CERTIFICATA",
            Self::INDIRIZZO_POSTA_ELETTRONICA_CERTIFICATA,
        ),
        ("INFONET_SERVICES_CORPORATION", Self::INFONET_SERVICES_CORPORATION),
        ("INTEL_CORPORATION_OSI", Self::INTEL_CORPORATION_OSI),
        ("INTERNATIONAL_NSAP", Self::INTERNATIONAL_NSAP),
        (
            "INTERNATIONAL_STANDARD_ISO_6523",
            Self::INTERNATIONAL_STANDARD_ISO_6523,
        ),
        ("INTERNET_IP_ADDRESSING", Self::INTERNET_IP_ADDRESSING),
        (
            "IOTA_IDENTIFIERS_FOR_ORGANIZATIONS",
            Self::IOTA_IDENTIFIERS_FOR_ORGANIZATIONS,
        ),
        ("ISO6523_ICDPCR", Self::ISO6523_ICDPCR),
        ("ISO_6523_ICD_BP", Self::ISO_6523_ICD_BP),
        (
            "ISO_REGISTER_FOR_STANDARDS_PRODUCING_ORGANIZATIONS",
            Self::ISO_REGISTER_FOR_STANDARDS_PRODUCING_ORGANIZATIONS,
        ),
        (
            "ITU_DATA_NETWORK_IDENTIFICATION_CODES",
            Self::ITU_DATA_NETWORK_IDENTIFICATION_CODES,
        ),
        ("JAPAN_CORPORATE_NUMBER", Self::JAPAN_CORPORATE_NUMBER),
        (
            "KOIOS_OPEN_TECHNICAL_DICTIONARY",
            Self::KOIOS_OPEN_TECHNICAL_DICTIONARY,
        ),
        ("KPN_OVN", Self::KPN_OVN),
        ("LEGAL_ENTITY_CODE_LITHUANIA", Self::LEGAL_ENTITY_CODE_LITHUANIA),
        ("LEGAL_ENTITY_IDENTIFIER_LEI", Self::LEGAL_ENTITY_IDENTIFIER_LEI),
        ("LEGO_OSI_NETWORK", Self::LEGO_OSI_NETWORK),
        ("LEITWEG_ID", Self::LEITWEG_ID),
        ("LE_NUMERO_NATIONAL", Self::LE_NUMERO_NATIONAL),
        ("LITHUANIAN_MILITARY_PKI", Self::LITHUANIAN_MILITARY_PKI),
        ("LUXEMBOURG_CP_CPS_INDEX", Self::LUXEMBOURG_CP_CPS_INDEX),
        ("LY_TUNNUS", Self::LY_TUNNUS),
        (
            "MADGE_NETWORKS_ICD_ATM_ADDRESSING",
            Self::MADGE_NETWORKS_ICD_ATM_ADDRESSING,
        ),
        ("MCI_OSI_NETWORK", Self::MCI_OSI_NETWORK),
        ("METADATA_REGISTRY_SUPPORT", Self::METADATA_REGISTRY_SUPPORT),
        ("MIGROS_NETWORK_M_NETOPZ", Self::MIGROS_NETWORK_M_NETOPZ),
        (
            "MITEL_TERMINAL_SWITCHING_EQUIPMENT",
            Self::MITEL_TERMINAL_SWITCHING_EQUIPMENT,
        ),
        (
            "NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA",
            Self::NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA,
        ),
        (
            "NATO_COMMERCIAL_AND_GOV_ENTITY_SYSTEM",
            Self::NATO_COMMERCIAL_AND_GOV_ENTITY_SYSTEM,
        ),
        ("NATO_ISO_6523_ICDE", Self::NATO_ISO_6523_ICDE),
        ("NAVISTAR_OSI_NETWORK", Self::NAVISTAR_OSI_NETWORK),
        ("NBS_OSI_NETWORK", Self::NBS_OSI_NETWORK),
        (
            "NETHERLANDS_CHAMBER_OF_COMMERCE_ESTABLISHMENT_NUMBER",
            Self::NETHERLANDS_CHAMBER_OF_COMMERCE_ESTABLISHMENT_NUMBER,
        ),
        ("NET_SERVICE_ID", Self::NET_SERVICE_ID),
        (
            "NIST_OSI_IMPLEMENTERS_WORKSHOP",
            Self::NIST_OSI_IMPLEMENTERS_WORKSHOP,
        ),
        ("NOBB_PRODUCT_NUMBER", Self::NOBB_PRODUCT_NUMBER),
        ("NOKIA_OBJECT_IDENTIFIERS_NOI", Self::NOKIA_OBJECT_IDENTIFIERS_NOI),
        ("NON_EU_BASED_COMPANY", Self::NON_EU_BASED_COMPANY),
        ("NORDUNET", Self::NORDUNET),
        ("NORWAY_ORGANISASJONSNUMMER", Self::NORWAY_ORGANISASJONSNUMMER),
        (
            "NORWEGIAN_TELECOMMUNICATIONS_AUTHORITY",
            Self::NORWEGIAN_TELECOMMUNICATIONS_AUTHORITY,
        ),
        ("OBJECT_IDENTIFIERS_IEEE", Self::OBJECT_IDENTIFIERS_IEEE),
        ("ODETTE_INTERNATIONAL", Self::ODETTE_INTERNATIONAL),
        (
            "ORGANISATIE_IDENTIFICATIE_NUMMER_OIN",
            Self::ORGANISATIE_IDENTIFICATIE_NUMMER_OIN,
        ),
        ("ORGANISATIONSNUMMER", Self::ORGANISATIONSNUMMER),
        ("ORGANIZATIONAL_IDENTIFIERS", Self::ORGANIZATIONAL_IDENTIFIERS),
        ("ORIGINNET", Self::ORIGINNET),
        (
            "OSF_DISTRIBUTED_COMPUTING_OBJECT_IDENTIFICATION",
            Self::OSF_DISTRIBUTED_COMPUTING_OBJECT_IDENTIFICATION,
        ),
        ("OSINZ", Self::OSINZ),
        (
            "OSI_AMATEUR_RADIO_ORGANIZATIONS",
            Self::OSI_AMATEUR_RADIO_ORGANIZATIONS,
        ),
        ("OSI_ASIA_OCEANIA_WORKSHOP", Self::OSI_ASIA_OCEANIA_WORKSHOP),
        ("OVTCODE", Self::OVTCODE),
        ("OZ_DOD_OSI_NETWORK", Self::OZ_DOD_OSI_NETWORK),
        (
            "PACIFIC_BELL_DATA_COMMUNICATIONS_NETWORK",
            Self::PACIFIC_BELL_DATA_COMMUNICATIONS_NETWORK,
        ),
        ("PARADINE_GMBH", Self::PARADINE_GMBH),
        ("PARTITA_IVA", Self::PARTITA_IVA),
        ("PENANGO_OBJECT_IDENTIFIERS", Self::PENANGO_OBJECT_IDENTIFIERS),
        ("PERCEVAL_OBJECT_CODE", Self::PERCEVAL_OBJECT_CODE),
        (
            "PILOG_ONTOLOGY_CODIFICATION_IDENTIFIER_POCI",
            Self::PILOG_ONTOLOGY_CODIFICATION_IDENTIFIER_POCI,
        ),
        ("PNG_ICD_SCHEME", Self::PNG_ICD_SCHEME),
        (
            "PORTUGUESE_CHAMBER_OF_COMMERCE",
            Self::PORTUGUESE_CHAMBER_OF_COMMERCE,
        ),
        (
            "PPF_PDP_EINVOICING_PLATFORM_FRANCE",
            Self::PPF_PDP_EINVOICING_PLATFORM_FRANCE,
        ),
        (
            "PRIORITY_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN",
            Self::PRIORITY_TELECOM_ATM_END_SYSTEM_ADDRESS_PLAN,
        ),
        ("PROLIST", Self::PROLIST),
        ("PSS_OBJECT_IDENTIFIERS", Self::PSS_OBJECT_IDENTIFIERS),
        (
            "QUALIFIED_INVOICE_ISSUER_NUMBER_JAPAN",
            Self::QUALIFIED_INVOICE_ISSUER_NUMBER_JAPAN,
        ),
        (
            "REGISTER_OF_NATURAL_PERSONS_LATVIA",
            Self::REGISTER_OF_NATURAL_PERSONS_LATVIA,
        ),
        (
            "REGISTRE_DU_COMMERCE_ET_DE_L_INDUSTRIE_RCI",
            Self::REGISTRE_DU_COMMERCE_ET_DE_L_INDUSTRIE_RCI,
        ),
        ("REUTER_OPEN_ADDRESS_STANDARD", Self::REUTER_OPEN_ADDRESS_STANDARD),
        ("RIDET", Self::RIDET),
        ("ROCHE_CORPORATE_NETWORK", Self::ROCHE_CORPORATE_NETWORK),
        ("ROUTE1_MOBINET", Self::ROUTE1_MOBINET),
        ("SAINT_GOBAIN", Self::SAINT_GOBAIN),
        ("SAVVIS_COMMUNICATIONS_AESA", Self::SAVVIS_COMMUNICATIONS_AESA),
        ("SECETI_OBJECT_IDENTIFIERS", Self::SECETI_OBJECT_IDENTIFIERS),
        ("SGW_OSI_INTERNETWORK", Self::SGW_OSI_INTERNETWORK),
        ("SIA_OBJECT_IDENTIFIERS", Self::SIA_OBJECT_IDENTIFIERS),
        ("SIEMENS_AG", Self::SIEMENS_AG),
        ("SIEMENS_CORPORATE_NETWORK", Self::SIEMENS_CORPORATE_NETWORK),
        (
            "SIEMENS_SUPERVISORY_SYSTEMS_NETWORK",
            Self::SIEMENS_SUPERVISORY_SYSTEMS_NETWORK,
        ),
        (
            "SINGAPORE_NATIONWIDE_EINVOICE_FRAMEWORK",
            Self::SINGAPORE_NATIONWIDE_EINVOICE_FRAMEWORK,
        ),
        (
            "SINGLE_TAXABLE_COMPANY_FRANCE",
            Self::SINGLE_TAXABLE_COMPANY_FRANCE,
        ),
        ("SIRENE", Self::SIRENE),
        ("SIRET_CODE", Self::SIRET_CODE),
        ("SISTEMA_ITALIANO_UNINFO", Self::SISTEMA_ITALIANO_UNINFO),
        (
            "SISTEMA_ITALIANO_UNINFO_NETWORK",
            Self::SISTEMA_ITALIANO_UNINFO_NETWORK,
        ),
        ("SITA_OBJECT_IDENTIFIER_TREE", Self::SITA_OBJECT_IDENTIFIER_TREE),
        (
            "SLOVAK_ICO_IDENTIFICATION_NUMBER",
            Self::SLOVAK_ICO_IDENTIFICATION_NUMBER,
        ),
        ("SMPTE", Self::SMPTE),
        ("SNA_OSI_NETWORK", Self::SNA_OSI_NETWORK),
        (
            "SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION",
            Self::SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION,
        ),
        ("SOFFEX_OSI", Self::SOFFEX_OSI),
        ("SOLVAY_OSI_CODING", Self::SOLVAY_OSI_CODING),
        (
            "SOUTH_AFRICAN_CODE_ALLOCATION",
            Self::SOUTH_AFRICAN_CODE_ALLOCATION,
        ),
        ("STANDARD_COMPANY_CODE", Self::STANDARD_COMPANY_CODE),
        ("STENTOR_ICD_CODING_SYSTEM", Self::STENTOR_ICD_CODING_SYSTEM),
        ("STEPNEXUS", Self::STEPNEXUS),
        ("SWEDISH_CHAMBERS_OF_COMMERCE", Self::SWEDISH_CHAMBERS_OF_COMMERCE),
        ("SWISSGUIDE_IDENTIFIER_SCHEME", Self::SWISSGUIDE_IDENTIFIER_SCHEME),
        ("SWISS_CHAMBERS_OF_COMMERCE", Self::SWISS_CHAMBERS_OF_COMMERCE),
        (
            "SWISS_FEDERAL_BUSINESS_IDENTIFICATION_NUMBER",
            Self::SWISS_FEDERAL_BUSINESS_IDENTIFICATION_NUMBER,
        ),
        (
            "SWISS_UNIQUE_BUSINESS_IDENTIFICATION_NUMBER",
            Self::SWISS_UNIQUE_BUSINESS_IDENTIFICATION_NUMBER,
        ),
        ("TAHITI", Self::TAHITI),
        (
            "TAXPAYER_REGISTRATION_CODE_LATVIA",
            Self::TAXPAYER_REGISTRATION_CODE_LATVIA,
        ),
        ("TC68_OID", Self::TC68_OID),
        ("TEIKOKU_COMPANY_CODE", Self::TEIKOKU_COMPANY_CODE),
        ("TELECOM_AUSTRALIA", Self::TELECOM_AUSTRALIA),
        ("TELETRUST_OBJECT_IDENTIFIERS", Self::TELETRUST_OBJECT_IDENTIFIERS),
        ("TELUS_CORPORATION", Self::TELUS_CORPORATION),
        (
            "THAI_INDUSTRIAL_STANDARDS_INSTITUTE_TISI",
            Self::THAI_INDUSTRIAL_STANDARDS_INSTITUTE_TISI,
        ),
        ("TOIMITUSOSOITE_ID", Self::TOIMITUSOSOITE_ID),
        ("TOSHIBA_TOPAS_CODE", Self::TOSHIBA_TOPAS_CODE),
        ("TRADEPLACE_TRADEPI_STANDARD", Self::TRADEPLACE_TRADEPI_STANDARD),
        (
            "TRUSTPOINT_OBJECT_IDENTIFIERS",
            Self::TRUSTPOINT_OBJECT_IDENTIFIERS,
        ),
        (
            "UAE_TAX_IDENTIFICATION_NUMBER",
            Self::UAE_TAX_IDENTIFICATION_NUMBER,
        ),
        ("UBL_BE_PARTY_IDENTIFIER", Self::UBL_BE_PARTY_IDENTIFIER),
        (
            "UK_NATIONAL_HEALTH_SERVICE_SCHEME",
            Self::UK_NATIONAL_HEALTH_SERVICE_SCHEME,
        ),
        (
            "UNIFIED_REGISTRATION_NUMBER_LATVIA",
            Self::UNIFIED_REGISTRATION_NUMBER_LATVIA,
        ),
        ("UNILEVER_GROUP_COMPANIES", Self::UNILEVER_GROUP_COMPANIES),
        ("USA_DOD_OSI_NETWORK", Self::USA_DOD_OSI_NETWORK),
        ("USA_FED_GOV_OSI_NETWORK", Self::USA_FED_GOV_OSI_NETWORK),
        ("USCIB", Self::USCIB),
        ("US_EPA_FACILITY_IDENTIFIER", Self::US_EPA_FACILITY_IDENTIFIER),
        ("UTC_UNIFORME_TRANSPORT_CODE", Self::UTC_UNIFORME_TRANSPORT_CODE),
        (
            "VODAFONE_IRELAND_OSI_ADDRESSING",
            Self::VODAFONE_IRELAND_OSI_ADDRESSING,
        ),
        ("VSA_FTP_CODE", Self::VSA_FTP_CODE),
        ("ZELLWEGEROSINET", Self::ZELLWEGEROSINET),
    ];
}
