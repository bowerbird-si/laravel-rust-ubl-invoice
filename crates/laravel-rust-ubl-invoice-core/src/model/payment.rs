//! Payment means, payee accounts, financial institution branches, payment mandates,
//! payment terms, and settlement periods.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use crate::codelists::UNCL4461;
use crate::{Decimal, UblDate, UblError};

/// Financial institution branch / BIC (`cac:FinancialInstitutionBranch`).
///
/// PHP equivalent: `NumNum\UBL\FinancialInstitutionBranch`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FinancialInstitutionBranch {
    pub(crate) id: Option<String>,
}

impl FinancialInstitutionBranch {
    /// Creates an empty [`FinancialInstitutionBranch`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID` (BIC / bank identifier).
    ///
    /// PHP equivalent: `FinancialInstitutionBranch::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `FinancialInstitutionBranch::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }
}

/// Payee bank account (`cac:PayeeFinancialAccount`).
///
/// PHP equivalent: `NumNum\UBL\PayeeFinancialAccount`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PayeeFinancialAccount {
    pub(crate) id: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) financial_institution_branch: Option<FinancialInstitutionBranch>,
}

impl PayeeFinancialAccount {
    /// Creates an empty [`PayeeFinancialAccount`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID` (IBAN or account identifier).
    ///
    /// PHP equivalent: `PayeeFinancialAccount::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets `cbc:Name` (account holder name).
    ///
    /// PHP equivalent: `PayeeFinancialAccount::setName()`.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `cac:FinancialInstitutionBranch`.
    ///
    /// PHP equivalent: `PayeeFinancialAccount::setFinancialInstitutionBranch()`.
    #[must_use]
    pub fn with_financial_institution_branch(mut self, branch: FinancialInstitutionBranch) -> Self {
        self.financial_institution_branch = Some(branch);
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `PayeeFinancialAccount::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cbc:Name`. PHP equivalent: `PayeeFinancialAccount::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cac:FinancialInstitutionBranch`.
    ///
    /// PHP equivalent: `PayeeFinancialAccount::getFinancialInstitutionBranch()`.
    #[must_use]
    pub fn financial_institution_branch(&self) -> Option<&FinancialInstitutionBranch> {
        self.financial_institution_branch.as_ref()
    }
}

/// Direct-debit payment mandate (`cac:PaymentMandate`).
///
/// PHP equivalent: `NumNum\UBL\PaymentMandate`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaymentMandate {
    pub(crate) id: Option<String>,
    pub(crate) payee_financial_account: Option<PayeeFinancialAccount>,
}

impl PaymentMandate {
    /// Creates an empty [`PaymentMandate`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `PaymentMandate::setId()`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets `cac:PayeeFinancialAccount`.
    ///
    /// PHP equivalent: `PaymentMandate::setPayeeFinancialAccount()`.
    #[must_use]
    pub fn with_payee_financial_account(mut self, account: PayeeFinancialAccount) -> Self {
        self.payee_financial_account = Some(account);
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `PaymentMandate::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cac:PayeeFinancialAccount`.
    ///
    /// PHP equivalent: `PaymentMandate::getPayeeFinancialAccount()`.
    #[must_use]
    pub fn payee_financial_account(&self) -> Option<&PayeeFinancialAccount> {
        self.payee_financial_account.as_ref()
    }
}

/// Default XML attributes emitted on `cbc:PaymentMeansCode` in `num-num/ubl-invoice`.
pub(crate) fn default_payment_means_code_attributes() -> Vec<(String, String)> {
    vec![
        ("listID".to_owned(), "UN/ECE 4461".to_owned()),
        ("listName".to_owned(), "Payment Means".to_owned()),
        (
            "listURI".to_owned(),
            "http://docs.oasis-open.org/ubl/os-UBL-2.0-update/cl/gc/default/PaymentMeansCode-2.0.gc"
                .to_owned(),
        ),
    ]
}

/// Payment instructions (`cac:PaymentMeans`).
///
/// Defaults `payment_means_code` to [`UNCL4461::INSTRUMENT_NOT_DEFINED`] (`"1"`) and sets the
/// standard UBL 2.0 `listID`/`listName`/`listURI` attributes. Pass `Vec::new()` to
/// [`PaymentMeans::with_payment_means_code_attributes`] for EN 16931 / Peppol BIS 3.0.
///
/// PHP equivalent: `NumNum\UBL\PaymentMeans`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentMeans {
    pub(crate) payment_means_code: Option<String>,
    pub(crate) payment_means_code_attributes: Vec<(String, String)>,
    pub(crate) payment_due_date: Option<UblDate>,
    pub(crate) instruction_id: Option<String>,
    pub(crate) instruction_note: Option<String>,
    pub(crate) payment_id: Option<String>,
    pub(crate) payee_financial_account: Option<PayeeFinancialAccount>,
    pub(crate) payment_mandate: Option<PaymentMandate>,
}

impl Default for PaymentMeans {
    fn default() -> Self {
        Self {
            payment_means_code: Some(UNCL4461::INSTRUMENT_NOT_DEFINED.to_owned()),
            payment_means_code_attributes: default_payment_means_code_attributes(),
            payment_due_date: None,
            instruction_id: None,
            instruction_note: None,
            payment_id: None,
            payee_financial_account: None,
            payment_mandate: None,
        }
    }
}

impl PaymentMeans {
    /// Creates a [`PaymentMeans`] with default code `"1"` and UN/ECE 4461 attributes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:PaymentMeansCode` (for example from [`UNCL4461`]).
    ///
    /// PHP equivalent: `PaymentMeans::setPaymentMeansCode($code)`.
    #[must_use]
    pub fn with_payment_means_code(mut self, code: impl Into<String>) -> Self {
        self.payment_means_code = Some(code.into());
        self
    }

    /// Replaces the XML attributes on `cbc:PaymentMeansCode`. Pass `Vec::new()` to omit them.
    ///
    /// PHP equivalent: `PaymentMeans::setPaymentMeansCode($code, $attributes)`.
    #[must_use]
    pub fn with_payment_means_code_attributes(mut self, attrs: Vec<(String, String)>) -> Self {
        self.payment_means_code_attributes = attrs;
        self
    }

    /// Sets `cbc:PaymentDueDate`. PHP equivalent: `PaymentMeans::setPaymentDueDate()`.
    #[must_use]
    pub fn with_payment_due_date(mut self, date: UblDate) -> Self {
        self.payment_due_date = Some(date);
        self
    }

    /// Sets `cbc:InstructionID`. PHP equivalent: `PaymentMeans::setInstructionId()`.
    #[must_use]
    pub fn with_instruction_id(mut self, id: impl Into<String>) -> Self {
        self.instruction_id = Some(id.into());
        self
    }

    /// Sets `cbc:InstructionNote`. PHP equivalent: `PaymentMeans::setInstructionNote()`.
    #[must_use]
    pub fn with_instruction_note(mut self, note: impl Into<String>) -> Self {
        self.instruction_note = Some(note.into());
        self
    }

    /// Sets `cbc:PaymentID`. PHP equivalent: `PaymentMeans::setPaymentId()`.
    #[must_use]
    pub fn with_payment_id(mut self, id: impl Into<String>) -> Self {
        self.payment_id = Some(id.into());
        self
    }

    /// Sets `cac:PayeeFinancialAccount`. PHP equivalent: `PaymentMeans::setPayeeFinancialAccount()`.
    #[must_use]
    pub fn with_payee_financial_account(mut self, account: PayeeFinancialAccount) -> Self {
        self.payee_financial_account = Some(account);
        self
    }

    /// Sets `cac:PaymentMandate`. PHP equivalent: `PaymentMeans::setPaymentMandate()`.
    #[must_use]
    pub fn with_payment_mandate(mut self, mandate: PaymentMandate) -> Self {
        self.payment_mandate = Some(mandate);
        self
    }

    /// Returns `cbc:PaymentMeansCode`. PHP equivalent: `PaymentMeans::getPaymentMeansCode()`.
    #[must_use]
    pub fn payment_means_code(&self) -> Option<&str> {
        self.payment_means_code.as_deref()
    }

    /// Returns the XML attributes on `cbc:PaymentMeansCode`.
    #[must_use]
    pub fn payment_means_code_attributes(&self) -> &[(String, String)] {
        &self.payment_means_code_attributes
    }

    /// Returns `cbc:PaymentDueDate`. PHP equivalent: `PaymentMeans::getPaymentDueDate()`.
    #[must_use]
    pub fn payment_due_date(&self) -> Option<UblDate> {
        self.payment_due_date
    }

    /// Returns `cbc:InstructionID`. PHP equivalent: `PaymentMeans::getInstructionId()`.
    #[must_use]
    pub fn instruction_id(&self) -> Option<&str> {
        self.instruction_id.as_deref()
    }

    /// Returns `cbc:InstructionNote`. PHP equivalent: `PaymentMeans::getInstructionNote()`.
    #[must_use]
    pub fn instruction_note(&self) -> Option<&str> {
        self.instruction_note.as_deref()
    }

    /// Returns `cbc:PaymentID`. PHP equivalent: `PaymentMeans::getPaymentId()`.
    #[must_use]
    pub fn payment_id(&self) -> Option<&str> {
        self.payment_id.as_deref()
    }

    /// Returns `cac:PayeeFinancialAccount`.
    ///
    /// PHP equivalent: `PaymentMeans::getPayeeFinancialAccount()`.
    #[must_use]
    pub fn payee_financial_account(&self) -> Option<&PayeeFinancialAccount> {
        self.payee_financial_account.as_ref()
    }

    /// Returns `cac:PaymentMandate`. PHP equivalent: `PaymentMeans::getPaymentMandate()`.
    #[must_use]
    pub fn payment_mandate(&self) -> Option<&PaymentMandate> {
        self.payment_mandate.as_ref()
    }
}

/// Settlement period (`cac:SettlementPeriod`) inside [`PaymentTerms`].
///
/// PHP equivalent: `NumNum\UBL\SettlementPeriod`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettlementPeriod {
    pub(crate) start_date: Option<UblDate>,
    pub(crate) end_date: Option<UblDate>,
}

impl SettlementPeriod {
    /// Creates an empty [`SettlementPeriod`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:StartDate`. PHP equivalent: `SettlementPeriod::setStartDate()`.
    #[must_use]
    pub fn with_start_date(mut self, date: UblDate) -> Self {
        self.start_date = Some(date);
        self
    }

    /// Sets `cbc:EndDate`. PHP equivalent: `SettlementPeriod::setEndDate()`.
    #[must_use]
    pub fn with_end_date(mut self, date: UblDate) -> Self {
        self.end_date = Some(date);
        self
    }

    /// Returns `cbc:StartDate`. PHP equivalent: `SettlementPeriod::getStartDate()`.
    #[must_use]
    pub fn start_date(&self) -> Option<UblDate> {
        self.start_date
    }

    /// Returns `cbc:EndDate`. PHP equivalent: `SettlementPeriod::getEndDate()`.
    #[must_use]
    pub fn end_date(&self) -> Option<UblDate> {
        self.end_date
    }

    /// Validates EN 16931 rule BR-CO-19: at least `start_date` or `end_date` must be set.
    ///
    /// PHP equivalent: `SettlementPeriod::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.start_date.is_none() && self.end_date.is_none() {
            return Err(UblError::Validation(
                "Missing startDate or endDate - at least one is required (BR-CO-19)".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Payment terms (`cac:PaymentTerms`).
///
/// PHP equivalent: `NumNum\UBL\PaymentTerms`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaymentTerms {
    pub(crate) note: Option<String>,
    pub(crate) settlement_discount_percent: Option<Decimal>,
    pub(crate) amount: Option<Decimal>,
    pub(crate) settlement_period: Option<SettlementPeriod>,
}

impl PaymentTerms {
    /// Creates an empty [`PaymentTerms`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:Note`. PHP equivalent: `PaymentTerms::setNote()`.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Sets `cbc:SettlementDiscountPercent`.
    ///
    /// PHP equivalent: `PaymentTerms::setSettlementDiscountPercent()`.
    #[must_use]
    pub fn with_settlement_discount_percent(mut self, percent: impl Into<Decimal>) -> Self {
        self.settlement_discount_percent = Some(percent.into());
        self
    }

    /// Sets `cbc:Amount`. PHP equivalent: `PaymentTerms::setAmount()`.
    #[must_use]
    pub fn with_amount(mut self, amount: impl Into<Decimal>) -> Self {
        self.amount = Some(amount.into());
        self
    }

    /// Sets `cac:SettlementPeriod`. PHP equivalent: `PaymentTerms::setSettlementPeriod()`.
    #[must_use]
    pub fn with_settlement_period(mut self, period: SettlementPeriod) -> Self {
        self.settlement_period = Some(period);
        self
    }

    /// Returns `cbc:Note`. PHP equivalent: `PaymentTerms::getNote()`.
    #[must_use]
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Returns `cbc:SettlementDiscountPercent`.
    ///
    /// PHP equivalent: `PaymentTerms::getSettlementDiscountPercent()`.
    #[must_use]
    pub fn settlement_discount_percent(&self) -> Option<&Decimal> {
        self.settlement_discount_percent.as_ref()
    }

    /// Returns `cbc:Amount`. PHP equivalent: `PaymentTerms::getAmount()`.
    #[must_use]
    pub fn amount(&self) -> Option<&Decimal> {
        self.amount.as_ref()
    }

    /// Returns `cac:SettlementPeriod`. PHP equivalent: `PaymentTerms::getSettlementPeriod()`.
    #[must_use]
    pub fn settlement_period(&self) -> Option<&SettlementPeriod> {
        self.settlement_period.as_ref()
    }
}
