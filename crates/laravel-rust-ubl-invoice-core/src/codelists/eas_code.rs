//! Peppol Electronic Address Scheme (EAS) codes.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT): `NumNum\UBL\EASCode`.

/// Peppol Electronic Address Scheme (EAS) codes.
///
/// PHP equivalent: `NumNum\UBL\EASCode`.
#[derive(Clone, Copy, Debug)]
pub struct EASCode;

impl EASCode {
    /// Code `9920`. PHP equivalent: `NumNum\UBL\EASCode::AGENCIA_ESPAÑOLA_DE_ADMINISTRACIÓN_TRIBUTARIA`.
    pub const AGENCIA_ESPANOLA_DE_ADMINISTRACION_TRIBUTARIA: &'static str = "9920";
    /// Code `9923`. PHP equivalent: `NumNum\UBL\EASCode::ALBANIA_VATNUMBER`.
    pub const ALBANIA_VATNUMBER: &'static str = "9923";
    /// Code `9922`. PHP equivalent: `NumNum\UBL\EASCode::ANDORRA_VATNUMBER`.
    pub const ANDORRA_VATNUMBER: &'static str = "9922";
    /// Code `0151`. PHP equivalent: `NumNum\UBL\EASCode::AUSTRALIAN_BUSINESS_NUMBER_SCHEME`.
    pub const AUSTRALIAN_BUSINESS_NUMBER_SCHEME: &'static str = "0151";
    /// Code `9956` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::BELGIAN_CROSSROAD_BANK_OF_ENTERPRISE_NUMBER`.
    pub const BELGIAN_CROSSROAD_BANK_OF_ENTERPRISE_NUMBER: &'static str = "9956";
    /// Code `9925`. PHP equivalent: `NumNum\UBL\EASCode::BELGIUM_VATNUMBER`.
    pub const BELGIUM_VATNUMBER: &'static str = "9925";
    /// Code `9924`. PHP equivalent: `NumNum\UBL\EASCode::BOSNIA_AND_HERZEGOVINA_VATNUMBER`.
    pub const BOSNIA_AND_HERZEGOVINA_VATNUMBER: &'static str = "9924";
    /// Code `9926`. PHP equivalent: `NumNum\UBL\EASCode::BULGARIA_VATNUMBER`.
    pub const BULGARIA_VATNUMBER: &'static str = "9926";
    /// Code `9913`. PHP equivalent: `NumNum\UBL\EASCode::BUSINESS_REGISTERS_NETWORK`.
    pub const BUSINESS_REGISTERS_NETWORK: &'static str = "9913";
    /// Code `0191`. PHP equivalent: `NumNum\UBL\EASCode::CENTRE_OF_REGISTERS_AND_INFORMATION_SYSTEMS_OF_THE_MINISTRY_OF_JUSTICE`.
    pub const CENTRE_OF_REGISTERS_AND_INFORMATION_SYSTEMS_OF_THE_MINISTRY_OF_JUSTICE: &'static str = "0191";
    /// Code `0210`. PHP equivalent: `NumNum\UBL\EASCode::CODICE_FISCALE`.
    pub const CODICE_FISCALE: &'static str = "0210";
    /// Code `0201`. PHP equivalent: `NumNum\UBL\EASCode::CODICE_UNIVOCO_UNITÀ_ORGANIZZATIVA_IPA`.
    pub const CODICE_UNIVOCO_UNITA_ORGANIZZATIVA_IPA: &'static str = "0201";
    /// Code `0188`. PHP equivalent: `NumNum\UBL\EASCode::CORPORATE_NUMBER_OF_THE_SOCIAL_SECURITY_AND_TAX_NUMBER_SYSTEM`.
    pub const CORPORATE_NUMBER_OF_THE_SOCIAL_SECURITY_AND_TAX_NUMBER_SYSTEM: &'static str = "0188";
    /// Code `9934`. PHP equivalent: `NumNum\UBL\EASCode::CROATIA_VATNUMBER`.
    pub const CROATIA_VATNUMBER: &'static str = "9934";
    /// Code `9928`. PHP equivalent: `NumNum\UBL\EASCode::CYPRUS_VATNUMBER`.
    pub const CYPRUS_VATNUMBER: &'static str = "9928";
    /// Code `9929`. PHP equivalent: `NumNum\UBL\EASCode::CZECH_REPUBLIC_VATNUMBER`.
    pub const CZECH_REPUBLIC_VATNUMBER: &'static str = "9929";
    /// Code `0096`. PHP equivalent: `NumNum\UBL\EASCode::DANISH_CHAMBER_OF_COMMERCE_SCHEME_EDIRA`.
    pub const DANISH_CHAMBER_OF_COMMERCE_SCHEME_EDIRA: &'static str = "0096";
    /// Code `9901`. PHP equivalent: `NumNum\UBL\EASCode::DANISH_MINISTRY_OF_THE_INTERIOR_AND_HEALTH`.
    pub const DANISH_MINISTRY_OF_THE_INTERIOR_AND_HEALTH: &'static str = "9901";
    /// Code `0184`. PHP equivalent: `NumNum\UBL\EASCode::DIGSTORG`.
    pub const DIGSTORG: &'static str = "0184";
    /// Code `0130`. PHP equivalent: `NumNum\UBL\EASCode::DIRECTORATES_OF_THE_EUROPEAN_COMMISSION`.
    pub const DIRECTORATES_OF_THE_EUROPEAN_COMMISSION: &'static str = "0130";
    /// Code `0060`. PHP equivalent: `NumNum\UBL\EASCode::DUNS_NUMBER`.
    pub const DUNS_NUMBER: &'static str = "0060";
    /// Code `9954` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::DUTCH_ORIGINATORS_IDENTIFICATION_NUMBER`.
    pub const DUTCH_ORIGINATORS_IDENTIFICATION_NUMBER: &'static str = "9954";
    /// Code `0190`. PHP equivalent: `NumNum\UBL\EASCode::DUTCH_ORIGINATOR_IDENTIFICATION_NUMBER`.
    pub const DUTCH_ORIGINATOR_IDENTIFICATION_NUMBER: &'static str = "0190";
    /// Code `0088`. PHP equivalent: `NumNum\UBL\EASCode::EAN_LOCATION_CODE`.
    pub const EAN_LOCATION_CODE: &'static str = "0088";
    /// Code `9959`. PHP equivalent: `NumNum\UBL\EASCode::EIN_USA_EMPLOYER_IDENTIFICATION_NUMBER`.
    pub const EIN_USA_EMPLOYER_IDENTIFICATION_NUMBER: &'static str = "9959";
    /// Code `0192`. PHP equivalent: `NumNum\UBL\EASCode::ENHETSREGISTERET_VED_BRONNOYSUNDREGISTERNE`.
    pub const ENHETSREGISTERET_VED_BRONNOYSUNDREGISTERNE: &'static str = "0192";
    /// Code `0208`. PHP equivalent: `NumNum\UBL\EASCode::ENTERPRISE_NUMBER`.
    pub const ENTERPRISE_NUMBER: &'static str = "0208";
    /// Code `0198`. PHP equivalent: `NumNum\UBL\EASCode::ERSTORG`.
    pub const ERSTORG: &'static str = "0198";
    /// Code `9931`. PHP equivalent: `NumNum\UBL\EASCode::ESTONIA_VATNUMBER`.
    pub const ESTONIA_VATNUMBER: &'static str = "9931";
    /// Code `0212`. PHP equivalent: `NumNum\UBL\EASCode::FINNISH_ORGANIZATION_IDENTIFIER`.
    pub const FINNISH_ORGANIZATION_IDENTIFIER: &'static str = "0212";
    /// Code `0213`. PHP equivalent: `NumNum\UBL\EASCode::FINNISH_ORGANIZATION_VALUE_ADD_TAX_IDENTIFIER`.
    pub const FINNISH_ORGANIZATION_VALUE_ADD_TAX_IDENTIFIER: &'static str = "0213";
    /// Code `9916` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::FIRMENIDENTIFIKATIONSNUMMER_AUSTRIA`.
    pub const FIRMENIDENTIFIKATIONSNUMMER_AUSTRIA: &'static str = "9916";
    /// Code `9957`. PHP equivalent: `NumNum\UBL\EASCode::FRANCE_VATNUMBER`.
    pub const FRANCE_VATNUMBER: &'static str = "9957";
    /// Code `0225`. PHP equivalent: `NumNum\UBL\EASCode::FRCTC_ELECTRONIC_ADDRESS`.
    pub const FRCTC_ELECTRONIC_ADDRESS: &'static str = "0225";
    /// Code `0097`. PHP equivalent: `NumNum\UBL\EASCode::FTI_EDIFORUM_ITALIA_EDIRA`.
    pub const FTI_EDIFORUM_ITALIA_EDIRA: &'static str = "0097";
    /// Code `9930`. PHP equivalent: `NumNum\UBL\EASCode::GERMANY_VATNUMBER`.
    pub const GERMANY_VATNUMBER: &'static str = "9930";
    /// Code `9958` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::GERMAN_LEITWEG_ID`.
    pub const GERMAN_LEITWEG_ID: &'static str = "9958";
    /// Code `9933`. PHP equivalent: `NumNum\UBL\EASCode::GREECE_VATNUMBER`.
    pub const GREECE_VATNUMBER: &'static str = "9933";
    /// Code `0209`. PHP equivalent: `NumNum\UBL\EASCode::GS1_IDENTIFICATION_KEYS`.
    pub const GS1_IDENTIFICATION_KEYS: &'static str = "0209";
    /// Code `9910`. PHP equivalent: `NumNum\UBL\EASCode::HUNGARY_VAT_NUMBER`.
    pub const HUNGARY_VAT_NUMBER: &'static str = "9910";
    /// Code `9917` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::ICELANDIC_NATIONAL_REGISTRY`.
    pub const ICELANDIC_NATIONAL_REGISTRY: &'static str = "9917";
    /// Code `0196`. PHP equivalent: `NumNum\UBL\EASCode::ICELAND_LEGAL_ID_FOR_INDIVIDUALS_AND_LEGAL_ENTITIES`.
    pub const ICELAND_LEGAL_ID_FOR_INDIVIDUALS_AND_LEGAL_ENTITIES: &'static str = "0196";
    /// Code `9921` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::INDICE_DELLE_PUBBLICHE_AMMINISTRAZIONI_ITALIA`.
    pub const INDICE_DELLE_PUBBLICHE_AMMINISTRAZIONI_ITALIA: &'static str = "9921";
    /// Code `0202`. PHP equivalent: `NumNum\UBL\EASCode::INDIRIZZO_DI_POSTA_ELETTRONICA_CERTIFICATA`.
    pub const INDIRIZZO_DI_POSTA_ELETTRONICA_CERTIFICATA: &'static str = "0202";
    /// Code `9935`. PHP equivalent: `NumNum\UBL\EASCode::IRELAND_VATNUMBER`.
    pub const IRELAND_VATNUMBER: &'static str = "9935";
    /// Code `9919`. PHP equivalent: `NumNum\UBL\EASCode::KENNZIFFER_DES_UNTERNEHMENSREGISTERS`.
    pub const KENNZIFFER_DES_UNTERNEHMENSREGISTERS: &'static str = "9919";
    /// Code `0106`. PHP equivalent: `NumNum\UBL\EASCode::KVK_NETHERLANDS_EDIRA`.
    pub const KVK_NETHERLANDS_EDIRA: &'static str = "0106";
    /// Code `9939`. PHP equivalent: `NumNum\UBL\EASCode::LATVIA_VATNUMBER`.
    pub const LATVIA_VATNUMBER: &'static str = "9939";
    /// Code `0200`. PHP equivalent: `NumNum\UBL\EASCode::LEGAL_ENTITY_CODE_LITHUANIA`.
    pub const LEGAL_ENTITY_CODE_LITHUANIA: &'static str = "0200";
    /// Code `0199`. PHP equivalent: `NumNum\UBL\EASCode::LEGAL_ENTITY_IDENTIFIER_LEI`.
    pub const LEGAL_ENTITY_IDENTIFIER_LEI: &'static str = "0199";
    /// Code `0204`. PHP equivalent: `NumNum\UBL\EASCode::LEITWEG_ID`.
    pub const LEITWEG_ID: &'static str = "0204";
    /// Code `9936`. PHP equivalent: `NumNum\UBL\EASCode::LIECHTENSTEIN_VATNUMBER`.
    pub const LIECHTENSTEIN_VATNUMBER: &'static str = "9936";
    /// Code `9937`. PHP equivalent: `NumNum\UBL\EASCode::LITHUANIA_VATNUMBER`.
    pub const LITHUANIA_VATNUMBER: &'static str = "9937";
    /// Code `9938`. PHP equivalent: `NumNum\UBL\EASCode::LUXEMBURG_VATNUMBER`.
    pub const LUXEMBURG_VATNUMBER: &'static str = "9938";
    /// Code `0037`. PHP equivalent: `NumNum\UBL\EASCode::LY_TUNNUS`.
    pub const LY_TUNNUS: &'static str = "0037";
    /// Code `9942`. PHP equivalent: `NumNum\UBL\EASCode::MACEDONIA_VATNUMBER`.
    pub const MACEDONIA_VATNUMBER: &'static str = "9942";
    /// Code `9943`. PHP equivalent: `NumNum\UBL\EASCode::MALTA_VATNUMBER`.
    pub const MALTA_VATNUMBER: &'static str = "9943";
    /// Code `9940`. PHP equivalent: `NumNum\UBL\EASCode::MONACO_VATNUMBER`.
    pub const MONACO_VATNUMBER: &'static str = "9940";
    /// Code `9941`. PHP equivalent: `NumNum\UBL\EASCode::MONTENEGRO_VATNUMBER`.
    pub const MONTENEGRO_VATNUMBER: &'static str = "9941";
    /// Code `0230`. PHP equivalent: `NumNum\UBL\EASCode::NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA`.
    pub const NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA: &'static str = "0230";
    /// Code `9912` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::NATIONAL_MINISTRIES_OF_ECONOMY`.
    pub const NATIONAL_MINISTRIES_OF_ECONOMY: &'static str = "9912";
    /// Code `9944`. PHP equivalent: `NumNum\UBL\EASCode::NETHERLANDS_VATNUMBER`.
    pub const NETHERLANDS_VATNUMBER: &'static str = "9944";
    /// Code `0215`. PHP equivalent: `NumNum\UBL\EASCode::NET_SERVICE_ID`.
    pub const NET_SERVICE_ID: &'static str = "0215";
    /// Code `9909` (deprecated in Peppol EAS). PHP equivalent: `NumNum\UBL\EASCode::NORWEGIAN_VAT_NUMBER`.
    pub const NORWEGIAN_VAT_NUMBER: &'static str = "9909";
    /// Code `0007`. PHP equivalent: `NumNum\UBL\EASCode::ORGANISATIONSNUMMER`.
    pub const ORGANISATIONSNUMMER: &'static str = "0007";
    /// Code `0216`. PHP equivalent: `NumNum\UBL\EASCode::OVTCODE`.
    pub const OVTCODE: &'static str = "0216";
    /// Code `0211`. PHP equivalent: `NumNum\UBL\EASCode::PARTITA_IVA`.
    pub const PARTITA_IVA: &'static str = "0211";
    /// Code `9945`. PHP equivalent: `NumNum\UBL\EASCode::POLAND_VATNUMBER`.
    pub const POLAND_VATNUMBER: &'static str = "9945";
    /// Code `9946`. PHP equivalent: `NumNum\UBL\EASCode::PORTUGAL_VATNUMBER`.
    pub const PORTUGAL_VATNUMBER: &'static str = "9946";
    /// Code `0221`. PHP equivalent: `NumNum\UBL\EASCode::REGISTERED_NUMBER_OF_THE_QUALIFIED_INVOICE_ISSUER_JAPAN`.
    pub const REGISTERED_NUMBER_OF_THE_QUALIFIED_INVOICE_ISSUER_JAPAN: &'static str = "0221";
    /// Code `9947`. PHP equivalent: `NumNum\UBL\EASCode::ROMANIA_VATNUMBER`.
    pub const ROMANIA_VATNUMBER: &'static str = "9947";
    /// Code `9951`. PHP equivalent: `NumNum\UBL\EASCode::SAN_MARINO_VATNUMBER`.
    pub const SAN_MARINO_VATNUMBER: &'static str = "9951";
    /// Code `0142`. PHP equivalent: `NumNum\UBL\EASCode::SECETI_OBJECT_IDENTIFIERS`.
    pub const SECETI_OBJECT_IDENTIFIERS: &'static str = "0142";
    /// Code `9948`. PHP equivalent: `NumNum\UBL\EASCode::SERBIA_VATNUMBER`.
    pub const SERBIA_VATNUMBER: &'static str = "9948";
    /// Code `0135`. PHP equivalent: `NumNum\UBL\EASCode::SIA_OBJECT_IDENTIFIERS`.
    pub const SIA_OBJECT_IDENTIFIERS: &'static str = "0135";
    /// Code `0195`. PHP equivalent: `NumNum\UBL\EASCode::SINGAPORE_UEN_IDENTIFIER`.
    pub const SINGAPORE_UEN_IDENTIFIER: &'static str = "0195";
    /// Code `0002`. PHP equivalent: `NumNum\UBL\EASCode::SIRENE`.
    pub const SIRENE: &'static str = "0002";
    /// Code `0009`. PHP equivalent: `NumNum\UBL\EASCode::SIRET_CODE`.
    pub const SIRET_CODE: &'static str = "0009";
    /// Code `9950`. PHP equivalent: `NumNum\UBL\EASCode::SLOVAKIA_VATNUMBER`.
    pub const SLOVAKIA_VATNUMBER: &'static str = "9950";
    /// Code `9949`. PHP equivalent: `NumNum\UBL\EASCode::SLOVENIA_VATNUMBER`.
    pub const SLOVENIA_VATNUMBER: &'static str = "9949";
    /// Code `9918`. PHP equivalent: `NumNum\UBL\EASCode::SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION_SWIFT`.
    pub const SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION_SWIFT: &'static str = "9918";
    /// Code `0183`. PHP equivalent: `NumNum\UBL\EASCode::SWISS_UIDB`.
    pub const SWISS_UIDB: &'static str = "0183";
    /// Code `9927`. PHP equivalent: `NumNum\UBL\EASCode::SWITZERLAND_VATNUMBER`.
    pub const SWITZERLAND_VATNUMBER: &'static str = "9927";
    /// Code `9952`. PHP equivalent: `NumNum\UBL\EASCode::TURKEY_VATNUMBER`.
    pub const TURKEY_VATNUMBER: &'static str = "9952";
    /// Code `0193`. PHP equivalent: `NumNum\UBL\EASCode::UBL_BE_PARTY_IDENTIFIER`.
    pub const UBL_BE_PARTY_IDENTIFIER: &'static str = "0193";
    /// Code `9932`. PHP equivalent: `NumNum\UBL\EASCode::UNITED_KINGDOM_VATNUMBER`.
    pub const UNITED_KINGDOM_VATNUMBER: &'static str = "9932";
    /// Code `9953`. PHP equivalent: `NumNum\UBL\EASCode::VATICAN_VATNUMBER`.
    pub const VATICAN_VATNUMBER: &'static str = "9953";
    /// Code `9915`. PHP equivalent: `NumNum\UBL\EASCode::ÖSTERREICHISCHES_VERWALTUNGS_BZW_ORGANISATIONSKENNZEICHEN`.
    pub const OESTERREICHISCHES_VERWALTUNGS_BZW_ORGANISATIONSKENNZEICHEN: &'static str = "9915";
    /// Code `9914`. PHP equivalent: `NumNum\UBL\EASCode::ÖSTERREICHISCHE_UMSATZSTEUER_IDENTIFIKATIONSNUMMER`.
    pub const OESTERREICHISCHE_UMSATZSTEUER_IDENTIFIKATIONSNUMMER: &'static str = "9914";

    /// All constants defined on [`EASCode`] as `(php_name, value)` pairs.
    pub const ALL: &'static [(&'static str, &'static str)] = &[
        (
            "AGENCIA_ESPA\u{00d1}OLA_DE_ADMINISTRACI\u{00d3}N_TRIBUTARIA",
            Self::AGENCIA_ESPANOLA_DE_ADMINISTRACION_TRIBUTARIA,
        ),
        ("ALBANIA_VATNUMBER", Self::ALBANIA_VATNUMBER),
        ("ANDORRA_VATNUMBER", Self::ANDORRA_VATNUMBER),
        (
            "AUSTRALIAN_BUSINESS_NUMBER_SCHEME",
            Self::AUSTRALIAN_BUSINESS_NUMBER_SCHEME,
        ),
        (
            "BELGIAN_CROSSROAD_BANK_OF_ENTERPRISE_NUMBER",
            Self::BELGIAN_CROSSROAD_BANK_OF_ENTERPRISE_NUMBER,
        ),
        ("BELGIUM_VATNUMBER", Self::BELGIUM_VATNUMBER),
        (
            "BOSNIA_AND_HERZEGOVINA_VATNUMBER",
            Self::BOSNIA_AND_HERZEGOVINA_VATNUMBER,
        ),
        ("BULGARIA_VATNUMBER", Self::BULGARIA_VATNUMBER),
        ("BUSINESS_REGISTERS_NETWORK", Self::BUSINESS_REGISTERS_NETWORK),
        (
            "CENTRE_OF_REGISTERS_AND_INFORMATION_SYSTEMS_OF_THE_MINISTRY_OF_JUSTICE",
            Self::CENTRE_OF_REGISTERS_AND_INFORMATION_SYSTEMS_OF_THE_MINISTRY_OF_JUSTICE,
        ),
        ("CODICE_FISCALE", Self::CODICE_FISCALE),
        (
            "CODICE_UNIVOCO_UNIT\u{00c0}_ORGANIZZATIVA_IPA",
            Self::CODICE_UNIVOCO_UNITA_ORGANIZZATIVA_IPA,
        ),
        (
            "CORPORATE_NUMBER_OF_THE_SOCIAL_SECURITY_AND_TAX_NUMBER_SYSTEM",
            Self::CORPORATE_NUMBER_OF_THE_SOCIAL_SECURITY_AND_TAX_NUMBER_SYSTEM,
        ),
        ("CROATIA_VATNUMBER", Self::CROATIA_VATNUMBER),
        ("CYPRUS_VATNUMBER", Self::CYPRUS_VATNUMBER),
        ("CZECH_REPUBLIC_VATNUMBER", Self::CZECH_REPUBLIC_VATNUMBER),
        (
            "DANISH_CHAMBER_OF_COMMERCE_SCHEME_EDIRA",
            Self::DANISH_CHAMBER_OF_COMMERCE_SCHEME_EDIRA,
        ),
        (
            "DANISH_MINISTRY_OF_THE_INTERIOR_AND_HEALTH",
            Self::DANISH_MINISTRY_OF_THE_INTERIOR_AND_HEALTH,
        ),
        ("DIGSTORG", Self::DIGSTORG),
        (
            "DIRECTORATES_OF_THE_EUROPEAN_COMMISSION",
            Self::DIRECTORATES_OF_THE_EUROPEAN_COMMISSION,
        ),
        ("DUNS_NUMBER", Self::DUNS_NUMBER),
        (
            "DUTCH_ORIGINATORS_IDENTIFICATION_NUMBER",
            Self::DUTCH_ORIGINATORS_IDENTIFICATION_NUMBER,
        ),
        (
            "DUTCH_ORIGINATOR_IDENTIFICATION_NUMBER",
            Self::DUTCH_ORIGINATOR_IDENTIFICATION_NUMBER,
        ),
        ("EAN_LOCATION_CODE", Self::EAN_LOCATION_CODE),
        (
            "EIN_USA_EMPLOYER_IDENTIFICATION_NUMBER",
            Self::EIN_USA_EMPLOYER_IDENTIFICATION_NUMBER,
        ),
        (
            "ENHETSREGISTERET_VED_BRONNOYSUNDREGISTERNE",
            Self::ENHETSREGISTERET_VED_BRONNOYSUNDREGISTERNE,
        ),
        ("ENTERPRISE_NUMBER", Self::ENTERPRISE_NUMBER),
        ("ERSTORG", Self::ERSTORG),
        ("ESTONIA_VATNUMBER", Self::ESTONIA_VATNUMBER),
        (
            "FINNISH_ORGANIZATION_IDENTIFIER",
            Self::FINNISH_ORGANIZATION_IDENTIFIER,
        ),
        (
            "FINNISH_ORGANIZATION_VALUE_ADD_TAX_IDENTIFIER",
            Self::FINNISH_ORGANIZATION_VALUE_ADD_TAX_IDENTIFIER,
        ),
        (
            "FIRMENIDENTIFIKATIONSNUMMER_AUSTRIA",
            Self::FIRMENIDENTIFIKATIONSNUMMER_AUSTRIA,
        ),
        ("FRANCE_VATNUMBER", Self::FRANCE_VATNUMBER),
        ("FRCTC_ELECTRONIC_ADDRESS", Self::FRCTC_ELECTRONIC_ADDRESS),
        ("FTI_EDIFORUM_ITALIA_EDIRA", Self::FTI_EDIFORUM_ITALIA_EDIRA),
        ("GERMANY_VATNUMBER", Self::GERMANY_VATNUMBER),
        ("GERMAN_LEITWEG_ID", Self::GERMAN_LEITWEG_ID),
        ("GREECE_VATNUMBER", Self::GREECE_VATNUMBER),
        ("GS1_IDENTIFICATION_KEYS", Self::GS1_IDENTIFICATION_KEYS),
        ("HUNGARY_VAT_NUMBER", Self::HUNGARY_VAT_NUMBER),
        ("ICELANDIC_NATIONAL_REGISTRY", Self::ICELANDIC_NATIONAL_REGISTRY),
        (
            "ICELAND_LEGAL_ID_FOR_INDIVIDUALS_AND_LEGAL_ENTITIES",
            Self::ICELAND_LEGAL_ID_FOR_INDIVIDUALS_AND_LEGAL_ENTITIES,
        ),
        (
            "INDICE_DELLE_PUBBLICHE_AMMINISTRAZIONI_ITALIA",
            Self::INDICE_DELLE_PUBBLICHE_AMMINISTRAZIONI_ITALIA,
        ),
        (
            "INDIRIZZO_DI_POSTA_ELETTRONICA_CERTIFICATA",
            Self::INDIRIZZO_DI_POSTA_ELETTRONICA_CERTIFICATA,
        ),
        ("IRELAND_VATNUMBER", Self::IRELAND_VATNUMBER),
        (
            "KENNZIFFER_DES_UNTERNEHMENSREGISTERS",
            Self::KENNZIFFER_DES_UNTERNEHMENSREGISTERS,
        ),
        ("KVK_NETHERLANDS_EDIRA", Self::KVK_NETHERLANDS_EDIRA),
        ("LATVIA_VATNUMBER", Self::LATVIA_VATNUMBER),
        ("LEGAL_ENTITY_CODE_LITHUANIA", Self::LEGAL_ENTITY_CODE_LITHUANIA),
        ("LEGAL_ENTITY_IDENTIFIER_LEI", Self::LEGAL_ENTITY_IDENTIFIER_LEI),
        ("LEITWEG_ID", Self::LEITWEG_ID),
        ("LIECHTENSTEIN_VATNUMBER", Self::LIECHTENSTEIN_VATNUMBER),
        ("LITHUANIA_VATNUMBER", Self::LITHUANIA_VATNUMBER),
        ("LUXEMBURG_VATNUMBER", Self::LUXEMBURG_VATNUMBER),
        ("LY_TUNNUS", Self::LY_TUNNUS),
        ("MACEDONIA_VATNUMBER", Self::MACEDONIA_VATNUMBER),
        ("MALTA_VATNUMBER", Self::MALTA_VATNUMBER),
        ("MONACO_VATNUMBER", Self::MONACO_VATNUMBER),
        ("MONTENEGRO_VATNUMBER", Self::MONTENEGRO_VATNUMBER),
        (
            "NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA",
            Self::NATIONAL_EINVOICING_FRAMEWORK_MALAYSIA,
        ),
        (
            "NATIONAL_MINISTRIES_OF_ECONOMY",
            Self::NATIONAL_MINISTRIES_OF_ECONOMY,
        ),
        ("NETHERLANDS_VATNUMBER", Self::NETHERLANDS_VATNUMBER),
        ("NET_SERVICE_ID", Self::NET_SERVICE_ID),
        ("NORWEGIAN_VAT_NUMBER", Self::NORWEGIAN_VAT_NUMBER),
        ("ORGANISATIONSNUMMER", Self::ORGANISATIONSNUMMER),
        ("OVTCODE", Self::OVTCODE),
        ("PARTITA_IVA", Self::PARTITA_IVA),
        ("POLAND_VATNUMBER", Self::POLAND_VATNUMBER),
        ("PORTUGAL_VATNUMBER", Self::PORTUGAL_VATNUMBER),
        (
            "REGISTERED_NUMBER_OF_THE_QUALIFIED_INVOICE_ISSUER_JAPAN",
            Self::REGISTERED_NUMBER_OF_THE_QUALIFIED_INVOICE_ISSUER_JAPAN,
        ),
        ("ROMANIA_VATNUMBER", Self::ROMANIA_VATNUMBER),
        ("SAN_MARINO_VATNUMBER", Self::SAN_MARINO_VATNUMBER),
        ("SECETI_OBJECT_IDENTIFIERS", Self::SECETI_OBJECT_IDENTIFIERS),
        ("SERBIA_VATNUMBER", Self::SERBIA_VATNUMBER),
        ("SIA_OBJECT_IDENTIFIERS", Self::SIA_OBJECT_IDENTIFIERS),
        ("SINGAPORE_UEN_IDENTIFIER", Self::SINGAPORE_UEN_IDENTIFIER),
        ("SIRENE", Self::SIRENE),
        ("SIRET_CODE", Self::SIRET_CODE),
        ("SLOVAKIA_VATNUMBER", Self::SLOVAKIA_VATNUMBER),
        ("SLOVENIA_VATNUMBER", Self::SLOVENIA_VATNUMBER),
        (
            "SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION_SWIFT",
            Self::SOCIETY_FOR_WORLDWIDE_INTERBANK_FINANCIAL_TELECOMMUNICATION_SWIFT,
        ),
        ("SWISS_UIDB", Self::SWISS_UIDB),
        ("SWITZERLAND_VATNUMBER", Self::SWITZERLAND_VATNUMBER),
        ("TURKEY_VATNUMBER", Self::TURKEY_VATNUMBER),
        ("UBL_BE_PARTY_IDENTIFIER", Self::UBL_BE_PARTY_IDENTIFIER),
        ("UNITED_KINGDOM_VATNUMBER", Self::UNITED_KINGDOM_VATNUMBER),
        ("VATICAN_VATNUMBER", Self::VATICAN_VATNUMBER),
        (
            "\u{00d6}STERREICHISCHES_VERWALTUNGS_BZW_ORGANISATIONSKENNZEICHEN",
            Self::OESTERREICHISCHES_VERWALTUNGS_BZW_ORGANISATIONSKENNZEICHEN,
        ),
        (
            "\u{00d6}STERREICHISCHE_UMSATZSTEUER_IDENTIFIKATIONSNUMMER",
            Self::OESTERREICHISCHE_UMSATZSTEUER_IDENTIFIKATIONSNUMMER,
        ),
    ];
}
