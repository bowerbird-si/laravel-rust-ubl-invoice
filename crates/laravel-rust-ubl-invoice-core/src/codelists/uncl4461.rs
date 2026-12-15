//! UNCL4461 payment means codes.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT): `NumNum\UBL\UNCL4461`.

/// UNCL4461 payment means codes.
///
/// PHP equivalent: `NumNum\UBL\UNCL4461`.
#[derive(Clone, Copy, Debug)]
pub struct UNCL4461;

impl UNCL4461 {
    /// Code `44`. PHP equivalent: `NumNum\UBL\UNCL4461::ACCEPTED_BILL_OF_EXCHANGE`.
    pub const ACCEPTED_BILL_OF_EXCHANGE: &'static str = "44";
    /// Code `17`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT`.
    pub const ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT: &'static str = "17";
    /// Code `18`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT`.
    pub const ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT: &'static str = "18";
    /// Code `32`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT`.
    pub const ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT: &'static str = "32";
    /// Code `33`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT`.
    pub const ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT: &'static str = "33";
    /// Code `28`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_CREDIT`.
    pub const ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_CREDIT: &'static str = "28";
    /// Code `29`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_DEBIT`.
    pub const ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_DEBIT: &'static str = "29";
    /// Code `19`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CORPORATE_TRADE_PAYMENT_CREDIT`.
    pub const ACH_DEMAND_CORPORATE_TRADE_PAYMENT_CREDIT: &'static str = "19";
    /// Code `27`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CORPORATE_TRADE_PAYMENT_DEBIT`.
    pub const ACH_DEMAND_CORPORATE_TRADE_PAYMENT_DEBIT: &'static str = "27";
    /// Code `6`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CREDIT`.
    pub const ACH_DEMAND_CREDIT: &'static str = "6";
    /// Code `5`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_CREDIT_REVERSAL`.
    pub const ACH_DEMAND_CREDIT_REVERSAL: &'static str = "5";
    /// Code `7`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_DEBIT`.
    pub const ACH_DEMAND_DEBIT: &'static str = "7";
    /// Code `4`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_DEMAND_DEBIT_REVERSAL`.
    pub const ACH_DEMAND_DEBIT_REVERSAL: &'static str = "4";
    /// Code `34`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_PREARRANGED_PAYMENT_AND_DEPOSIT`.
    pub const ACH_PREARRANGED_PAYMENT_AND_DEPOSIT: &'static str = "34";
    /// Code `35`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT`.
    pub const ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT: &'static str = "35";
    /// Code `36`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT`.
    pub const ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT: &'static str = "36";
    /// Code `41`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT`.
    pub const ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT: &'static str = "41";
    /// Code `43`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT`.
    pub const ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT: &'static str = "43";
    /// Code `39`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_CREDIT`.
    pub const ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_CREDIT: &'static str = "39";
    /// Code `40`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_DEBIT`.
    pub const ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_DEBIT: &'static str = "40";
    /// Code `37`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_CREDIT`.
    pub const ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_CREDIT: &'static str = "37";
    /// Code `38`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_DEBIT`.
    pub const ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_DEBIT: &'static str = "38";
    /// Code `13`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CREDIT`.
    pub const ACH_SAVINGS_CREDIT: &'static str = "13";
    /// Code `11`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_CREDIT_REVERSAL`.
    pub const ACH_SAVINGS_CREDIT_REVERSAL: &'static str = "11";
    /// Code `14`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_DEBIT`.
    pub const ACH_SAVINGS_DEBIT: &'static str = "14";
    /// Code `12`. PHP equivalent: `NumNum\UBL\UNCL4461::ACH_SAVINGS_DEBIT_REVERSAL`.
    pub const ACH_SAVINGS_DEBIT_REVERSAL: &'static str = "12";
    /// Code `2`. PHP equivalent: `NumNum\UBL\UNCL4461::AUTOMATED_CLEARING_HOUSE_CREDIT`.
    pub const AUTOMATED_CLEARING_HOUSE_CREDIT: &'static str = "2";
    /// Code `3`. PHP equivalent: `NumNum\UBL\UNCL4461::AUTOMATED_CLEARING_HOUSE_DEBIT`.
    pub const AUTOMATED_CLEARING_HOUSE_DEBIT: &'static str = "3";
    /// Code `21`. PHP equivalent: `NumNum\UBL\UNCL4461::BANKERS_DRAFT`.
    pub const BANKERS_DRAFT: &'static str = "21";
    /// Code `56`. PHP equivalent: `NumNum\UBL\UNCL4461::BANKGIRO`.
    pub const BANKGIRO: &'static str = "56";
    /// Code `48`. PHP equivalent: `NumNum\UBL\UNCL4461::BANK_CARD`.
    pub const BANK_CARD: &'static str = "48";
    /// Code `23`. PHP equivalent: `NumNum\UBL\UNCL4461::BANK_CHEQUE_ISSUED_BY_A_BANKING_OR_SIMILAR_ESTABLISHMENT`.
    pub const BANK_CHEQUE_ISSUED_BY_A_BANKING_OR_SIMILAR_ESTABLISHMENT: &'static str = "23";
    /// Code `78`. PHP equivalent: `NumNum\UBL\UNCL4461::BILL_DRAWN_BY_CREDITOR_ON_THIRD_PARTY_ACCEPTED_AND_ENDORSED_BY_BANK`.
    pub const BILL_DRAWN_BY_CREDITOR_ON_THIRD_PARTY_ACCEPTED_AND_ENDORSED_BY_BANK: &'static str = "78";
    /// Code `75`. PHP equivalent: `NumNum\UBL\UNCL4461::BILL_DRAWN_BY_THE_CREDITOR_ENDORSED_BY_ANOTHER_BANK`.
    pub const BILL_DRAWN_BY_THE_CREDITOR_ENDORSED_BY_ANOTHER_BANK: &'static str = "75";
    /// Code `74`. PHP equivalent: `NumNum\UBL\UNCL4461::BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK`.
    pub const BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK: &'static str = "74";
    /// Code `76`. PHP equivalent: `NumNum\UBL\UNCL4461::BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK_AND_ENDORSED_BY_A_THIRD_PARTY`.
    pub const BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK_AND_ENDORSED_BY_A_THIRD_PARTY: &'static str = "76";
    /// Code `77`. PHP equivalent: `NumNum\UBL\UNCL4461::BILL_DRAWN_BY_THE_CREDITOR_ON_A_THIRD_PARTY`.
    pub const BILL_DRAWN_BY_THE_CREDITOR_ON_A_THIRD_PARTY: &'static str = "77";
    /// Code `70`. PHP equivalent: `NumNum\UBL\UNCL4461::BILL_DRAWN_BY_THE_CREDITOR_ON_THE_DEBTOR`.
    pub const BILL_DRAWN_BY_THE_CREDITOR_ON_THE_DEBTOR: &'static str = "70";
    /// Code `24`. PHP equivalent: `NumNum\UBL\UNCL4461::BILL_OF_EXCHANGE_AWAITING_ACCEPTANCE`.
    pub const BILL_OF_EXCHANGE_AWAITING_ACCEPTANCE: &'static str = "24";
    /// Code `15`. PHP equivalent: `NumNum\UBL\UNCL4461::BOOKENTRY_CREDIT`.
    pub const BOOKENTRY_CREDIT: &'static str = "15";
    /// Code `16`. PHP equivalent: `NumNum\UBL\UNCL4461::BOOKENTRY_DEBIT`.
    pub const BOOKENTRY_DEBIT: &'static str = "16";
    /// Code `22`. PHP equivalent: `NumNum\UBL\UNCL4461::CERTIFIED_BANKERS_DRAFT`.
    pub const CERTIFIED_BANKERS_DRAFT: &'static str = "22";
    /// Code `25`. PHP equivalent: `NumNum\UBL\UNCL4461::CERTIFIED_CHEQUE`.
    pub const CERTIFIED_CHEQUE: &'static str = "25";
    /// Code `20`. PHP equivalent: `NumNum\UBL\UNCL4461::CHEQUE`.
    pub const CHEQUE: &'static str = "20";
    /// Code `97`. PHP equivalent: `NumNum\UBL\UNCL4461::CLEARING_BETWEEN_PARTNERS`.
    pub const CLEARING_BETWEEN_PARTNERS: &'static str = "97";
    /// Code `54`. PHP equivalent: `NumNum\UBL\UNCL4461::CREDIT_CARD`.
    pub const CREDIT_CARD: &'static str = "54";
    /// Code `30`. PHP equivalent: `NumNum\UBL\UNCL4461::CREDIT_TRANSFER`.
    pub const CREDIT_TRANSFER: &'static str = "30";
    /// Code `55`. PHP equivalent: `NumNum\UBL\UNCL4461::DEBIT_CARD`.
    pub const DEBIT_CARD: &'static str = "55";
    /// Code `31`. PHP equivalent: `NumNum\UBL\UNCL4461::DEBIT_TRANSFER`.
    pub const DEBIT_TRANSFER: &'static str = "31";
    /// Code `49`. PHP equivalent: `NumNum\UBL\UNCL4461::DIRECT_DEBIT`.
    pub const DIRECT_DEBIT: &'static str = "49";
    /// Code `95`. PHP equivalent: `NumNum\UBL\UNCL4461::FREE_FORMAT_GIRO`.
    pub const FREE_FORMAT_GIRO: &'static str = "95";
    /// Code `51`. PHP equivalent: `NumNum\UBL\UNCL4461::FR_NORME_6_97_TELEREGLEMENT_CFONB`.
    pub const FR_NORME_6_97_TELEREGLEMENT_CFONB: &'static str = "51";
    /// Code `8`. PHP equivalent: `NumNum\UBL\UNCL4461::HOLD`.
    pub const HOLD: &'static str = "8";
    /// Code `47`. PHP equivalent: `NumNum\UBL\UNCL4461::HOME_BANKING_DEBIT_TRANSFER`.
    pub const HOME_BANKING_DEBIT_TRANSFER: &'static str = "47";
    /// Code `1`. PHP equivalent: `NumNum\UBL\UNCL4461::INSTRUMENT_NOT_DEFINED`.
    pub const INSTRUMENT_NOT_DEFINED: &'static str = "1";
    /// Code `46`. PHP equivalent: `NumNum\UBL\UNCL4461::INTERBANK_DEBIT_TRANSFER`.
    pub const INTERBANK_DEBIT_TRANSFER: &'static str = "46";
    /// Code `10`. PHP equivalent: `NumNum\UBL\UNCL4461::IN_CASH`.
    pub const IN_CASH: &'static str = "10";
    /// Code `26`. PHP equivalent: `NumNum\UBL\UNCL4461::LOCAL_CHEQUE`.
    pub const LOCAL_CHEQUE: &'static str = "26";
    /// Code `ZZZ`. PHP equivalent: `NumNum\UBL\UNCL4461::MUTUALLY_DEFINED`.
    pub const MUTUALLY_DEFINED: &'static str = "ZZZ";
    /// Code `9`. PHP equivalent: `NumNum\UBL\UNCL4461::NATIONAL_OR_REGIONAL_CLEARING`.
    pub const NATIONAL_OR_REGIONAL_CLEARING: &'static str = "9";
    /// Code `91`. PHP equivalent: `NumNum\UBL\UNCL4461::NOT_TRANSFERABLE_BANKERS_DRAFT`.
    pub const NOT_TRANSFERABLE_BANKERS_DRAFT: &'static str = "91";
    /// Code `92`. PHP equivalent: `NumNum\UBL\UNCL4461::NOT_TRANSFERABLE_LOCAL_CHEQUE`.
    pub const NOT_TRANSFERABLE_LOCAL_CHEQUE: &'static str = "92";
    /// Code `68`. PHP equivalent: `NumNum\UBL\UNCL4461::ONLINE_PAYMENT_SERVICE`.
    pub const ONLINE_PAYMENT_SERVICE: &'static str = "68";
    /// Code `50`. PHP equivalent: `NumNum\UBL\UNCL4461::PAYMENT_BY_POSTGIRO`.
    pub const PAYMENT_BY_POSTGIRO: &'static str = "50";
    /// Code `42`. PHP equivalent: `NumNum\UBL\UNCL4461::PAYMENT_TO_BANK_ACCOUNT`.
    pub const PAYMENT_TO_BANK_ACCOUNT: &'static str = "42";
    /// Code `60`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE`.
    pub const PROMISSORY_NOTE: &'static str = "60";
    /// Code `64`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE_SIGNED_BY_A_BANK`.
    pub const PROMISSORY_NOTE_SIGNED_BY_A_BANK: &'static str = "64";
    /// Code `65`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE_SIGNED_BY_A_BANK_AND_ENDORSED_BY_ANOTHER_BANK`.
    pub const PROMISSORY_NOTE_SIGNED_BY_A_BANK_AND_ENDORSED_BY_ANOTHER_BANK: &'static str = "65";
    /// Code `66`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY`.
    pub const PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY: &'static str = "66";
    /// Code `67`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY_AND_ENDORSED_BY_A_BANK`.
    pub const PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY_AND_ENDORSED_BY_A_BANK: &'static str = "67";
    /// Code `61`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR`.
    pub const PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR: &'static str = "61";
    /// Code `62`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_BANK`.
    pub const PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_BANK: &'static str = "62";
    /// Code `63`. PHP equivalent: `NumNum\UBL\UNCL4461::PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_THIRD_PARTY`.
    pub const PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_THIRD_PARTY: &'static str = "63";
    /// Code `45`. PHP equivalent: `NumNum\UBL\UNCL4461::REFERENCED_HOME_BANKING_CREDIT_TRANSFER`.
    pub const REFERENCED_HOME_BANKING_CREDIT_TRANSFER: &'static str = "45";
    /// Code `93`. PHP equivalent: `NumNum\UBL\UNCL4461::REFERENCE_GIRO`.
    pub const REFERENCE_GIRO: &'static str = "93";
    /// Code `96`. PHP equivalent: `NumNum\UBL\UNCL4461::REQUESTED_METHOD_FOR_PAYMENT_WAS_NOT_USED`.
    pub const REQUESTED_METHOD_FOR_PAYMENT_WAS_NOT_USED: &'static str = "96";
    /// Code `58`. PHP equivalent: `NumNum\UBL\UNCL4461::SEPA_CREDIT_TRANSFER`.
    pub const SEPA_CREDIT_TRANSFER: &'static str = "58";
    /// Code `59`. PHP equivalent: `NumNum\UBL\UNCL4461::SEPA_DIRECT_DEBIT`.
    pub const SEPA_DIRECT_DEBIT: &'static str = "59";
    /// Code `57`. PHP equivalent: `NumNum\UBL\UNCL4461::STANDING_AGREEMENT`.
    pub const STANDING_AGREEMENT: &'static str = "57";
    /// Code `52`. PHP equivalent: `NumNum\UBL\UNCL4461::URGENT_COMMERCIAL_PAYMENT`.
    pub const URGENT_COMMERCIAL_PAYMENT: &'static str = "52";
    /// Code `94`. PHP equivalent: `NumNum\UBL\UNCL4461::URGENT_GIRO`.
    pub const URGENT_GIRO: &'static str = "94";
    /// Code `53`. PHP equivalent: `NumNum\UBL\UNCL4461::URGENT_TREASURY_PAYMENT`.
    pub const URGENT_TREASURY_PAYMENT: &'static str = "53";

    /// All constants defined on [`UNCL4461`] as `(php_name, value)` pairs.
    pub const ALL: &'static [(&'static str, &'static str)] = &[
        ("ACCEPTED_BILL_OF_EXCHANGE", Self::ACCEPTED_BILL_OF_EXCHANGE),
        (
            "ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT",
            Self::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT,
        ),
        (
            "ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT",
            Self::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT,
        ),
        (
            "ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT",
            Self::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT,
        ),
        (
            "ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT",
            Self::ACH_DEMAND_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT,
        ),
        (
            "ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_CREDIT",
            Self::ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_CREDIT,
        ),
        (
            "ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_DEBIT",
            Self::ACH_DEMAND_CORPORATE_TRADE_EXCHANGE_DEBIT,
        ),
        (
            "ACH_DEMAND_CORPORATE_TRADE_PAYMENT_CREDIT",
            Self::ACH_DEMAND_CORPORATE_TRADE_PAYMENT_CREDIT,
        ),
        (
            "ACH_DEMAND_CORPORATE_TRADE_PAYMENT_DEBIT",
            Self::ACH_DEMAND_CORPORATE_TRADE_PAYMENT_DEBIT,
        ),
        ("ACH_DEMAND_CREDIT", Self::ACH_DEMAND_CREDIT),
        ("ACH_DEMAND_CREDIT_REVERSAL", Self::ACH_DEMAND_CREDIT_REVERSAL),
        ("ACH_DEMAND_DEBIT", Self::ACH_DEMAND_DEBIT),
        ("ACH_DEMAND_DEBIT_REVERSAL", Self::ACH_DEMAND_DEBIT_REVERSAL),
        (
            "ACH_PREARRANGED_PAYMENT_AND_DEPOSIT",
            Self::ACH_PREARRANGED_PAYMENT_AND_DEPOSIT,
        ),
        (
            "ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT",
            Self::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_CREDIT,
        ),
        (
            "ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT",
            Self::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_DEBIT,
        ),
        (
            "ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT",
            Self::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_CREDIT,
        ),
        (
            "ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT",
            Self::ACH_SAVINGS_CASH_CONCENTRATION_OR_DISBURSEMENT_PLUS_DEBIT,
        ),
        (
            "ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_CREDIT",
            Self::ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_CREDIT,
        ),
        (
            "ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_DEBIT",
            Self::ACH_SAVINGS_CORPORATE_TRADE_EXCHANGE_DEBIT,
        ),
        (
            "ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_CREDIT",
            Self::ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_CREDIT,
        ),
        (
            "ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_DEBIT",
            Self::ACH_SAVINGS_CORPORATE_TRADE_PAYMENT_DEBIT,
        ),
        ("ACH_SAVINGS_CREDIT", Self::ACH_SAVINGS_CREDIT),
        ("ACH_SAVINGS_CREDIT_REVERSAL", Self::ACH_SAVINGS_CREDIT_REVERSAL),
        ("ACH_SAVINGS_DEBIT", Self::ACH_SAVINGS_DEBIT),
        ("ACH_SAVINGS_DEBIT_REVERSAL", Self::ACH_SAVINGS_DEBIT_REVERSAL),
        (
            "AUTOMATED_CLEARING_HOUSE_CREDIT",
            Self::AUTOMATED_CLEARING_HOUSE_CREDIT,
        ),
        (
            "AUTOMATED_CLEARING_HOUSE_DEBIT",
            Self::AUTOMATED_CLEARING_HOUSE_DEBIT,
        ),
        ("BANKERS_DRAFT", Self::BANKERS_DRAFT),
        ("BANKGIRO", Self::BANKGIRO),
        ("BANK_CARD", Self::BANK_CARD),
        (
            "BANK_CHEQUE_ISSUED_BY_A_BANKING_OR_SIMILAR_ESTABLISHMENT",
            Self::BANK_CHEQUE_ISSUED_BY_A_BANKING_OR_SIMILAR_ESTABLISHMENT,
        ),
        (
            "BILL_DRAWN_BY_CREDITOR_ON_THIRD_PARTY_ACCEPTED_AND_ENDORSED_BY_BANK",
            Self::BILL_DRAWN_BY_CREDITOR_ON_THIRD_PARTY_ACCEPTED_AND_ENDORSED_BY_BANK,
        ),
        (
            "BILL_DRAWN_BY_THE_CREDITOR_ENDORSED_BY_ANOTHER_BANK",
            Self::BILL_DRAWN_BY_THE_CREDITOR_ENDORSED_BY_ANOTHER_BANK,
        ),
        (
            "BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK",
            Self::BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK,
        ),
        (
            "BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK_AND_ENDORSED_BY_A_THIRD_PARTY",
            Self::BILL_DRAWN_BY_THE_CREDITOR_ON_A_BANK_AND_ENDORSED_BY_A_THIRD_PARTY,
        ),
        (
            "BILL_DRAWN_BY_THE_CREDITOR_ON_A_THIRD_PARTY",
            Self::BILL_DRAWN_BY_THE_CREDITOR_ON_A_THIRD_PARTY,
        ),
        (
            "BILL_DRAWN_BY_THE_CREDITOR_ON_THE_DEBTOR",
            Self::BILL_DRAWN_BY_THE_CREDITOR_ON_THE_DEBTOR,
        ),
        (
            "BILL_OF_EXCHANGE_AWAITING_ACCEPTANCE",
            Self::BILL_OF_EXCHANGE_AWAITING_ACCEPTANCE,
        ),
        ("BOOKENTRY_CREDIT", Self::BOOKENTRY_CREDIT),
        ("BOOKENTRY_DEBIT", Self::BOOKENTRY_DEBIT),
        ("CERTIFIED_BANKERS_DRAFT", Self::CERTIFIED_BANKERS_DRAFT),
        ("CERTIFIED_CHEQUE", Self::CERTIFIED_CHEQUE),
        ("CHEQUE", Self::CHEQUE),
        ("CLEARING_BETWEEN_PARTNERS", Self::CLEARING_BETWEEN_PARTNERS),
        ("CREDIT_CARD", Self::CREDIT_CARD),
        ("CREDIT_TRANSFER", Self::CREDIT_TRANSFER),
        ("DEBIT_CARD", Self::DEBIT_CARD),
        ("DEBIT_TRANSFER", Self::DEBIT_TRANSFER),
        ("DIRECT_DEBIT", Self::DIRECT_DEBIT),
        ("FREE_FORMAT_GIRO", Self::FREE_FORMAT_GIRO),
        (
            "FR_NORME_6_97_TELEREGLEMENT_CFONB",
            Self::FR_NORME_6_97_TELEREGLEMENT_CFONB,
        ),
        ("HOLD", Self::HOLD),
        ("HOME_BANKING_DEBIT_TRANSFER", Self::HOME_BANKING_DEBIT_TRANSFER),
        ("INSTRUMENT_NOT_DEFINED", Self::INSTRUMENT_NOT_DEFINED),
        ("INTERBANK_DEBIT_TRANSFER", Self::INTERBANK_DEBIT_TRANSFER),
        ("IN_CASH", Self::IN_CASH),
        ("LOCAL_CHEQUE", Self::LOCAL_CHEQUE),
        ("MUTUALLY_DEFINED", Self::MUTUALLY_DEFINED),
        (
            "NATIONAL_OR_REGIONAL_CLEARING",
            Self::NATIONAL_OR_REGIONAL_CLEARING,
        ),
        (
            "NOT_TRANSFERABLE_BANKERS_DRAFT",
            Self::NOT_TRANSFERABLE_BANKERS_DRAFT,
        ),
        (
            "NOT_TRANSFERABLE_LOCAL_CHEQUE",
            Self::NOT_TRANSFERABLE_LOCAL_CHEQUE,
        ),
        ("ONLINE_PAYMENT_SERVICE", Self::ONLINE_PAYMENT_SERVICE),
        ("PAYMENT_BY_POSTGIRO", Self::PAYMENT_BY_POSTGIRO),
        ("PAYMENT_TO_BANK_ACCOUNT", Self::PAYMENT_TO_BANK_ACCOUNT),
        ("PROMISSORY_NOTE", Self::PROMISSORY_NOTE),
        (
            "PROMISSORY_NOTE_SIGNED_BY_A_BANK",
            Self::PROMISSORY_NOTE_SIGNED_BY_A_BANK,
        ),
        (
            "PROMISSORY_NOTE_SIGNED_BY_A_BANK_AND_ENDORSED_BY_ANOTHER_BANK",
            Self::PROMISSORY_NOTE_SIGNED_BY_A_BANK_AND_ENDORSED_BY_ANOTHER_BANK,
        ),
        (
            "PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY",
            Self::PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY,
        ),
        (
            "PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY_AND_ENDORSED_BY_A_BANK",
            Self::PROMISSORY_NOTE_SIGNED_BY_A_THIRD_PARTY_AND_ENDORSED_BY_A_BANK,
        ),
        (
            "PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR",
            Self::PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR,
        ),
        (
            "PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_BANK",
            Self::PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_BANK,
        ),
        (
            "PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_THIRD_PARTY",
            Self::PROMISSORY_NOTE_SIGNED_BY_THE_DEBTOR_AND_ENDORSED_BY_A_THIRD_PARTY,
        ),
        (
            "REFERENCED_HOME_BANKING_CREDIT_TRANSFER",
            Self::REFERENCED_HOME_BANKING_CREDIT_TRANSFER,
        ),
        ("REFERENCE_GIRO", Self::REFERENCE_GIRO),
        (
            "REQUESTED_METHOD_FOR_PAYMENT_WAS_NOT_USED",
            Self::REQUESTED_METHOD_FOR_PAYMENT_WAS_NOT_USED,
        ),
        ("SEPA_CREDIT_TRANSFER", Self::SEPA_CREDIT_TRANSFER),
        ("SEPA_DIRECT_DEBIT", Self::SEPA_DIRECT_DEBIT),
        ("STANDING_AGREEMENT", Self::STANDING_AGREEMENT),
        ("URGENT_COMMERCIAL_PAYMENT", Self::URGENT_COMMERCIAL_PAYMENT),
        ("URGENT_GIRO", Self::URGENT_GIRO),
        ("URGENT_TREASURY_PAYMENT", Self::URGENT_TREASURY_PAYMENT),
    ];
}
