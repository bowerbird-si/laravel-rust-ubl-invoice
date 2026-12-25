//! Party, address, country, contact, legal entity, and tax scheme models.
//!
//! Ported from `num-num/ubl-invoice` v2.4.1 (MIT).

use crate::UblError;
use crate::model::TaxScheme;

/// ISO 3166-1 country element (`cac:Country` / `cac:OriginCountry`).
///
/// PHP equivalent: `NumNum\UBL\Country`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Country {
    pub(crate) identification_code: Option<String>,
    pub(crate) list_id: Option<String>,
}

impl Country {
    /// Creates an empty [`Country`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the ISO 3166-1 alpha-2 country code (`cbc:IdentificationCode`).
    ///
    /// PHP equivalent: `Country::setIdentificationCode()`.
    #[must_use]
    pub fn with_identification_code(mut self, code: impl Into<String>) -> Self {
        self.identification_code = Some(code.into());
        self
    }

    /// Sets the `listID` marker. When non-empty, serialization emits `listID="ISO3166-1:Alpha2"`.
    ///
    /// PHP equivalent: `Country::setListId()`.
    #[must_use]
    pub fn with_list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = Some(list_id.into());
        self
    }

    /// Returns the country identification code. PHP equivalent: `Country::getIdentificationCode()`.
    #[must_use]
    pub fn identification_code(&self) -> Option<&str> {
        self.identification_code.as_deref()
    }

    /// Returns the `listID` value. PHP equivalent: `Country::getListId()`.
    #[must_use]
    pub fn list_id(&self) -> Option<&str> {
        self.list_id.as_deref()
    }
}

/// Free-form address line (`cac:AddressLine`).
///
/// PHP equivalent: `NumNum\UBL\AddressLine`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddressLine {
    pub(crate) line: Option<String>,
}

impl AddressLine {
    /// Creates an empty [`AddressLine`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the address line text (`cbc:Line`). PHP equivalent: `AddressLine::setLine()`.
    #[must_use]
    pub fn with_line(mut self, line: impl Into<String>) -> Self {
        self.line = Some(line.into());
        self
    }

    /// Returns the address line text. PHP equivalent: `AddressLine::getLine()`.
    #[must_use]
    pub fn line(&self) -> Option<&str> {
        self.line.as_deref()
    }

    /// Checks that `cbc:Line` is set, as the schema requires. PHP has no such check and writes the
    /// element without it.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.line.is_none() {
            return Err(UblError::Validation("Missing AddressLine Line".to_owned()));
        }
        Ok(())
    }
}

/// Postal or physical address (`cac:PostalAddress` / `cac:Address`).
///
/// PHP equivalent: `NumNum\UBL\Address`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Address {
    pub(crate) street_name: Option<String>,
    pub(crate) additional_street_name: Option<String>,
    pub(crate) building_number: Option<String>,
    pub(crate) city_name: Option<String>,
    pub(crate) postal_zone: Option<String>,
    pub(crate) country_subentity: Option<String>,
    pub(crate) address_lines: Vec<AddressLine>,
    pub(crate) country: Option<Country>,
}

impl Address {
    /// Creates an empty [`Address`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:StreetName`. PHP equivalent: `Address::setStreetName()`.
    #[must_use]
    pub fn with_street_name(mut self, value: impl Into<String>) -> Self {
        self.street_name = Some(value.into());
        self
    }

    /// Sets `cbc:AdditionalStreetName`. PHP equivalent: `Address::setAdditionalStreetName()`.
    #[must_use]
    pub fn with_additional_street_name(mut self, value: impl Into<String>) -> Self {
        self.additional_street_name = Some(value.into());
        self
    }

    /// Sets `cbc:BuildingNumber`. PHP equivalent: `Address::setBuildingNumber()`.
    #[must_use]
    pub fn with_building_number(mut self, value: impl Into<String>) -> Self {
        self.building_number = Some(value.into());
        self
    }

    /// Sets `cbc:CityName`. PHP equivalent: `Address::setCityName()`.
    #[must_use]
    pub fn with_city_name(mut self, value: impl Into<String>) -> Self {
        self.city_name = Some(value.into());
        self
    }

    /// Sets `cbc:PostalZone`. PHP equivalent: `Address::setPostalZone()`.
    #[must_use]
    pub fn with_postal_zone(mut self, value: impl Into<String>) -> Self {
        self.postal_zone = Some(value.into());
        self
    }

    /// Sets `cbc:CountrySubentity`. PHP equivalent: `Address::setCountrySubentity()`.
    #[must_use]
    pub fn with_country_subentity(mut self, value: impl Into<String>) -> Self {
        self.country_subentity = Some(value.into());
        self
    }

    /// Replaces `cac:AddressLine` entries. PHP equivalent: `Address::setAddressLines()`.
    #[must_use]
    pub fn with_address_lines(mut self, lines: Vec<AddressLine>) -> Self {
        self.address_lines = lines;
        self
    }

    /// Appends a single `cac:AddressLine`. PHP equivalent: `Address::addAddressLine()`.
    #[must_use]
    pub fn add_address_line(mut self, line: AddressLine) -> Self {
        self.address_lines.push(line);
        self
    }

    /// Sets `cac:Country`. PHP equivalent: `Address::setCountry()`.
    #[must_use]
    pub fn with_country(mut self, country: Country) -> Self {
        self.country = Some(country);
        self
    }

    /// Returns `cbc:StreetName`. PHP equivalent: `Address::getStreetName()`.
    #[must_use]
    pub fn street_name(&self) -> Option<&str> {
        self.street_name.as_deref()
    }

    /// Returns `cbc:AdditionalStreetName`. PHP equivalent: `Address::getAdditionalStreetName()`.
    #[must_use]
    pub fn additional_street_name(&self) -> Option<&str> {
        self.additional_street_name.as_deref()
    }

    /// Returns `cbc:BuildingNumber`. PHP equivalent: `Address::getBuildingNumber()`.
    #[must_use]
    pub fn building_number(&self) -> Option<&str> {
        self.building_number.as_deref()
    }

    /// Returns `cbc:CityName`. PHP equivalent: `Address::getCityName()`.
    #[must_use]
    pub fn city_name(&self) -> Option<&str> {
        self.city_name.as_deref()
    }

    /// Returns `cbc:PostalZone`. PHP equivalent: `Address::getPostalZone()`.
    #[must_use]
    pub fn postal_zone(&self) -> Option<&str> {
        self.postal_zone.as_deref()
    }

    /// Returns `cbc:CountrySubentity`. PHP equivalent: `Address::getCountrySubentity()`.
    #[must_use]
    pub fn country_subentity(&self) -> Option<&str> {
        self.country_subentity.as_deref()
    }

    /// Returns all `cac:AddressLine` entries. PHP equivalent: `Address::getAddressLines()`.
    #[must_use]
    pub fn address_lines(&self) -> &[AddressLine] {
        &self.address_lines
    }

    /// Returns `cac:Country`. PHP equivalent: `Address::getCountry()`.
    #[must_use]
    pub fn country(&self) -> Option<&Country> {
        self.country.as_ref()
    }
}

/// Contact details (`cac:Contact` / `cac:AccountingContact`).
///
/// PHP equivalent: `NumNum\UBL\Contact`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contact {
    pub(crate) id: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) telephone: Option<String>,
    pub(crate) telefax: Option<String>,
    pub(crate) electronic_mail: Option<String>,
}

impl Contact {
    /// Creates an empty [`Contact`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:ID`. PHP equivalent: `Contact::setId()`.
    #[must_use]
    pub fn with_id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Sets `cbc:Name`. PHP equivalent: `Contact::setName()`.
    #[must_use]
    pub fn with_name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `cbc:Telephone`. PHP equivalent: `Contact::setTelephone()`.
    #[must_use]
    pub fn with_telephone(mut self, value: impl Into<String>) -> Self {
        self.telephone = Some(value.into());
        self
    }

    /// Sets `cbc:Telefax`. PHP equivalent: `Contact::setTelefax()`.
    #[must_use]
    pub fn with_telefax(mut self, value: impl Into<String>) -> Self {
        self.telefax = Some(value.into());
        self
    }

    /// Sets `cbc:ElectronicMail`. PHP equivalent: `Contact::setElectronicMail()`.
    #[must_use]
    pub fn with_electronic_mail(mut self, value: impl Into<String>) -> Self {
        self.electronic_mail = Some(value.into());
        self
    }

    /// Returns `cbc:ID`. PHP equivalent: `Contact::getId()`.
    #[must_use]
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns `cbc:Name`. PHP equivalent: `Contact::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cbc:Telephone`. PHP equivalent: `Contact::getTelephone()`.
    #[must_use]
    pub fn telephone(&self) -> Option<&str> {
        self.telephone.as_deref()
    }

    /// Returns `cbc:Telefax`. PHP equivalent: `Contact::getTelefax()`.
    #[must_use]
    pub fn telefax(&self) -> Option<&str> {
        self.telefax.as_deref()
    }

    /// Returns `cbc:ElectronicMail`. PHP equivalent: `Contact::getElectronicMail()`.
    #[must_use]
    pub fn electronic_mail(&self) -> Option<&str> {
        self.electronic_mail.as_deref()
    }
}

/// Party legal registration details (`cac:PartyLegalEntity`).
///
/// PHP equivalent: `NumNum\UBL\LegalEntity`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LegalEntity {
    pub(crate) registration_name: Option<String>,
    pub(crate) company_id: Option<String>,
    pub(crate) company_id_attributes: Option<Vec<(String, String)>>,
    pub(crate) company_legal_form: Option<String>,
    pub(crate) company_legal_form_attributes: Option<Vec<(String, String)>>,
}

impl LegalEntity {
    /// Creates an empty [`LegalEntity`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:RegistrationName`. PHP equivalent: `LegalEntity::setRegistrationName()`.
    #[must_use]
    pub fn with_registration_name(mut self, value: impl Into<String>) -> Self {
        self.registration_name = Some(value.into());
        self
    }

    /// Sets `cbc:CompanyID`. PHP equivalent: `LegalEntity::setCompanyId($id)`.
    #[must_use]
    pub fn with_company_id(mut self, value: impl Into<String>) -> Self {
        self.company_id = Some(value.into());
        self
    }

    /// Sets `cbc:CompanyID` together with XML attributes (for example `schemeID`).
    ///
    /// PHP equivalent: `LegalEntity::setCompanyId($id, $attributes)`.
    #[must_use]
    pub fn with_company_id_and_attributes(
        mut self,
        value: impl Into<String>,
        attributes: Vec<(String, String)>,
    ) -> Self {
        self.company_id = Some(value.into());
        self.company_id_attributes = Some(attributes);
        self
    }

    /// Sets `cbc:CompanyLegalForm`. PHP equivalent: `LegalEntity::setCompanyLegalForm($legalForm)`.
    #[must_use]
    pub fn with_company_legal_form(mut self, value: impl Into<String>) -> Self {
        self.company_legal_form = Some(value.into());
        self
    }

    /// Sets `cbc:CompanyLegalForm` together with XML attributes.
    ///
    /// PHP equivalent: `LegalEntity::setCompanyLegalForm($legalForm, $attributes)`.
    #[must_use]
    pub fn with_company_legal_form_and_attributes(
        mut self,
        value: impl Into<String>,
        attributes: Vec<(String, String)>,
    ) -> Self {
        self.company_legal_form = Some(value.into());
        self.company_legal_form_attributes = Some(attributes);
        self
    }

    /// Returns `cbc:RegistrationName`. PHP equivalent: `LegalEntity::getRegistrationName()`.
    #[must_use]
    pub fn registration_name(&self) -> Option<&str> {
        self.registration_name.as_deref()
    }

    /// Returns `cbc:CompanyID`. PHP equivalent: `LegalEntity::getCompanyId()`.
    #[must_use]
    pub fn company_id(&self) -> Option<&str> {
        self.company_id.as_deref()
    }

    /// Returns `cbc:CompanyID` attributes. PHP equivalent: `LegalEntity::getCompanyIdAttributes()`.
    #[must_use]
    pub fn company_id_attributes(&self) -> Option<&[(String, String)]> {
        self.company_id_attributes.as_deref()
    }

    /// Returns the `schemeID` attribute of `cbc:CompanyID`, if set.
    ///
    /// PHP equivalent: `LegalEntity::getCompanyIdSchemeId()`.
    #[must_use]
    pub fn company_id_scheme_id(&self) -> Option<&str> {
        self.company_id_attributes
            .as_deref()?
            .iter()
            .find(|(k, _)| k == "schemeID")
            .map(|(_, v)| v.as_str())
    }

    /// Returns `cbc:CompanyLegalForm`.
    #[must_use]
    pub fn company_legal_form(&self) -> Option<&str> {
        self.company_legal_form.as_deref()
    }

    /// Returns `cbc:CompanyLegalForm` attributes.
    #[must_use]
    pub fn company_legal_form_attributes(&self) -> Option<&[(String, String)]> {
        self.company_legal_form_attributes.as_deref()
    }
}

/// Party tax registration details (`cac:PartyTaxScheme`).
///
/// PHP equivalent: `NumNum\UBL\PartyTaxScheme`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartyTaxScheme {
    pub(crate) registration_name: Option<String>,
    pub(crate) company_id: Option<String>,
    pub(crate) tax_scheme: Option<TaxScheme>,
}

impl PartyTaxScheme {
    /// Creates an empty [`PartyTaxScheme`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:RegistrationName`. PHP equivalent: `PartyTaxScheme::setRegistrationName()`.
    #[must_use]
    pub fn with_registration_name(mut self, value: impl Into<String>) -> Self {
        self.registration_name = Some(value.into());
        self
    }

    /// Sets `cbc:CompanyID` (VAT identifier). PHP equivalent: `PartyTaxScheme::setCompanyId()`.
    #[must_use]
    pub fn with_company_id(mut self, value: impl Into<String>) -> Self {
        self.company_id = Some(value.into());
        self
    }

    /// Sets `cac:TaxScheme`. PHP equivalent: `PartyTaxScheme::setTaxScheme()`.
    #[must_use]
    pub fn with_tax_scheme(mut self, scheme: TaxScheme) -> Self {
        self.tax_scheme = Some(scheme);
        self
    }

    /// Returns `cbc:RegistrationName`. PHP equivalent: `PartyTaxScheme::getRegistrationName()`.
    #[must_use]
    pub fn registration_name(&self) -> Option<&str> {
        self.registration_name.as_deref()
    }

    /// Returns `cbc:CompanyID`. PHP equivalent: `PartyTaxScheme::getCompanyId()`.
    #[must_use]
    pub fn company_id(&self) -> Option<&str> {
        self.company_id.as_deref()
    }

    /// Returns `cac:TaxScheme`. PHP equivalent: `PartyTaxScheme::getTaxScheme()`.
    #[must_use]
    pub fn tax_scheme(&self) -> Option<&TaxScheme> {
        self.tax_scheme.as_ref()
    }

    /// Validates that `tax_scheme` is present.
    ///
    /// PHP equivalent: `PartyTaxScheme::validate()`.
    pub fn validate(&self) -> Result<(), UblError> {
        if self.tax_scheme.is_none() {
            return Err(UblError::Validation("Missing TaxScheme".to_owned()));
        }
        Ok(())
    }
}

/// Trading party (`cac:Party` / `cac:DeliveryParty`).
///
/// PHP equivalent: `NumNum\UBL\Party`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Party {
    pub(crate) name: Option<String>,
    pub(crate) party_identification_id: Option<String>,
    pub(crate) party_identification_scheme_id: Option<String>,
    pub(crate) party_identification_scheme_name: Option<String>,
    pub(crate) postal_address: Option<Address>,
    pub(crate) physical_location: Option<Address>,
    pub(crate) contact: Option<Contact>,
    pub(crate) party_tax_scheme: Option<PartyTaxScheme>,
    pub(crate) legal_entity: Option<LegalEntity>,
    pub(crate) endpoint_id: Option<String>,
    pub(crate) endpoint_id_scheme_id: Option<String>,
}

impl Party {
    /// Creates an empty [`Party`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cac:PartyName/cbc:Name`. PHP equivalent: `Party::setName()`.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `cac:PartyIdentification/cbc:ID`. PHP equivalent: `Party::setPartyIdentificationId()`.
    #[must_use]
    pub fn with_party_identification_id(mut self, id: impl Into<String>) -> Self {
        self.party_identification_id = Some(id.into());
        self
    }

    /// Sets the `schemeID` attribute on `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Party::setPartyIdentificationSchemeId()`.
    #[must_use]
    pub fn with_party_identification_scheme_id(mut self, scheme_id: impl Into<String>) -> Self {
        self.party_identification_scheme_id = Some(scheme_id.into());
        self
    }

    /// Sets the `schemeName` attribute on `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Party::setPartyIdentificationSchemeName()`.
    #[must_use]
    pub fn with_party_identification_scheme_name(mut self, scheme_name: impl Into<String>) -> Self {
        self.party_identification_scheme_name = Some(scheme_name.into());
        self
    }

    /// Sets `cac:PostalAddress`. PHP equivalent: `Party::setPostalAddress()`.
    #[must_use]
    pub fn with_postal_address(mut self, address: Address) -> Self {
        self.postal_address = Some(address);
        self
    }

    /// Sets `cac:PhysicalLocation/cac:Address`. PHP equivalent: `Party::setPhysicalLocation()`.
    #[must_use]
    pub fn with_physical_location(mut self, address: Address) -> Self {
        self.physical_location = Some(address);
        self
    }

    /// Sets `cac:Contact`. PHP equivalent: `Party::setContact()`.
    #[must_use]
    pub fn with_contact(mut self, contact: Contact) -> Self {
        self.contact = Some(contact);
        self
    }

    /// Sets `cac:PartyTaxScheme`. PHP equivalent: `Party::setPartyTaxScheme()`.
    #[must_use]
    pub fn with_party_tax_scheme(mut self, scheme: PartyTaxScheme) -> Self {
        self.party_tax_scheme = Some(scheme);
        self
    }

    /// Sets `cac:PartyLegalEntity`. PHP equivalent: `Party::setLegalEntity()`.
    #[must_use]
    pub fn with_legal_entity(mut self, entity: LegalEntity) -> Self {
        self.legal_entity = Some(entity);
        self
    }

    /// Sets `cbc:EndpointID` and its `schemeID` (for example from [`crate::EASCode`]).
    ///
    /// Numeric scheme IDs are zero-padded to four digits during XML serialization (matching PHP).
    ///
    /// PHP equivalent: `Party::setEndpointId($endpointID, $schemeID)`.
    #[must_use]
    pub fn with_endpoint_id(mut self, endpoint_id: impl Into<String>, scheme_id: impl Into<String>) -> Self {
        self.endpoint_id = Some(endpoint_id.into());
        self.endpoint_id_scheme_id = Some(scheme_id.into());
        self
    }

    /// Returns `cac:PartyName/cbc:Name`. PHP equivalent: `Party::getName()`.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns `cac:PartyIdentification/cbc:ID`. PHP equivalent: `Party::getPartyIdentificationId()`.
    #[must_use]
    pub fn party_identification_id(&self) -> Option<&str> {
        self.party_identification_id.as_deref()
    }

    /// Returns `schemeID` of `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Party::getPartyIdentificationSchemeId()`.
    #[must_use]
    pub fn party_identification_scheme_id(&self) -> Option<&str> {
        self.party_identification_scheme_id.as_deref()
    }

    /// Returns `schemeName` of `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `Party::getPartyIdentificationSchemeName()`.
    #[must_use]
    pub fn party_identification_scheme_name(&self) -> Option<&str> {
        self.party_identification_scheme_name.as_deref()
    }

    /// Returns `cac:PostalAddress`. PHP equivalent: `Party::getPostalAddress()`.
    #[must_use]
    pub fn postal_address(&self) -> Option<&Address> {
        self.postal_address.as_ref()
    }

    /// Returns `cac:PhysicalLocation/cac:Address`. PHP equivalent: `Party::getPhysicalLocation()`.
    #[must_use]
    pub fn physical_location(&self) -> Option<&Address> {
        self.physical_location.as_ref()
    }

    /// Returns `cac:Contact`. PHP equivalent: `Party::getContact()`.
    #[must_use]
    pub fn contact(&self) -> Option<&Contact> {
        self.contact.as_ref()
    }

    /// Returns `cac:PartyTaxScheme`. PHP equivalent: `Party::getPartyTaxScheme()`.
    #[must_use]
    pub fn party_tax_scheme(&self) -> Option<&PartyTaxScheme> {
        self.party_tax_scheme.as_ref()
    }

    /// Returns `cac:PartyLegalEntity`. PHP equivalent: `Party::getLegalEntity()`.
    #[must_use]
    pub fn legal_entity(&self) -> Option<&LegalEntity> {
        self.legal_entity.as_ref()
    }

    /// Returns `cbc:EndpointID`. PHP equivalent: `Party::getEndpointId()`.
    #[must_use]
    pub fn endpoint_id(&self) -> Option<&str> {
        self.endpoint_id.as_deref()
    }

    /// Returns the `schemeID` of `cbc:EndpointID`. PHP equivalent: `Party::getEndpointIDSchemeId()`.
    #[must_use]
    pub fn endpoint_id_scheme_id(&self) -> Option<&str> {
        self.endpoint_id_scheme_id.as_deref()
    }
}

/// Wrapper for supplier or customer accounting party (`cac:AccountingSupplierParty` / `cac:AccountingCustomerParty`).
///
/// PHP equivalent: `NumNum\UBL\AccountingParty`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountingParty {
    pub(crate) supplier_assigned_account_id: Option<String>,
    pub(crate) party: Option<Party>,
    pub(crate) accounting_contact: Option<Contact>,
}

impl AccountingParty {
    /// Creates an empty [`AccountingParty`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cbc:SupplierAssignedAccountID`.
    ///
    /// PHP equivalent: `AccountingParty::setSupplierAssignedAccountId()`.
    #[must_use]
    pub fn with_supplier_assigned_account_id(mut self, value: impl Into<String>) -> Self {
        self.supplier_assigned_account_id = Some(value.into());
        self
    }

    /// Sets `cac:Party`. PHP equivalent: `AccountingParty::setParty()`.
    #[must_use]
    pub fn with_party(mut self, party: Party) -> Self {
        self.party = Some(party);
        self
    }

    /// Sets `cac:AccountingContact`. PHP equivalent: `AccountingParty::setAccountingContact()`.
    #[must_use]
    pub fn with_accounting_contact(mut self, contact: Contact) -> Self {
        self.accounting_contact = Some(contact);
        self
    }

    /// Returns `cbc:SupplierAssignedAccountID`.
    ///
    /// PHP equivalent: `AccountingParty::getSupplierAssignedAccountId()`.
    #[must_use]
    pub fn supplier_assigned_account_id(&self) -> Option<&str> {
        self.supplier_assigned_account_id.as_deref()
    }

    /// Returns `cac:Party`. PHP equivalent: `AccountingParty::getParty()`.
    #[must_use]
    pub fn party(&self) -> Option<&Party> {
        self.party.as_ref()
    }

    /// Returns `cac:AccountingContact`. PHP equivalent: `AccountingParty::getAccountingContact()`.
    #[must_use]
    pub fn accounting_contact(&self) -> Option<&Contact> {
        self.accounting_contact.as_ref()
    }
}

/// Payee party when different from the seller (`cac:PayeeParty`).
///
/// PHP equivalent: `NumNum\UBL\PayeeParty`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PayeeParty {
    pub(crate) party_identification_id: Option<String>,
    pub(crate) party_identification_scheme_id: Option<String>,
    pub(crate) party_name: Option<String>,
    pub(crate) party_legal_entity_company_id: Option<String>,
    pub(crate) party_legal_entity_company_scheme_id: Option<String>,
}

impl PayeeParty {
    /// Creates an empty [`PayeeParty`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `PayeeParty::setPartyIdentificationId()`.
    #[must_use]
    pub fn with_party_identification_id(mut self, id: impl Into<String>) -> Self {
        self.party_identification_id = Some(id.into());
        self
    }

    /// Sets `schemeID` on `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `PayeeParty::setPartyIdentificationSchemeId()`.
    #[must_use]
    pub fn with_party_identification_scheme_id(mut self, scheme_id: impl Into<String>) -> Self {
        self.party_identification_scheme_id = Some(scheme_id.into());
        self
    }

    /// Sets `cac:PartyName/cbc:Name`. PHP equivalent: `PayeeParty::setPartyName()`.
    #[must_use]
    pub fn with_party_name(mut self, name: impl Into<String>) -> Self {
        self.party_name = Some(name.into());
        self
    }

    /// Sets `cac:PartyLegalEntity/cbc:CompanyID`.
    ///
    /// PHP equivalent: `PayeeParty::setPartyLegalEntityCompanyId()`.
    #[must_use]
    pub fn with_party_legal_entity_company_id(mut self, id: impl Into<String>) -> Self {
        self.party_legal_entity_company_id = Some(id.into());
        self
    }

    /// Sets `schemeID` read from `cac:PartyLegalEntity/cbc:CompanyID`.
    ///
    /// PHP equivalent: `PayeeParty::setPartyLegalEntityCompanySchemeId()`.
    #[must_use]
    pub fn with_party_legal_entity_company_scheme_id(mut self, scheme_id: impl Into<String>) -> Self {
        self.party_legal_entity_company_scheme_id = Some(scheme_id.into());
        self
    }

    /// Returns `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `PayeeParty::getPartyIdentificationId()`.
    #[must_use]
    pub fn party_identification_id(&self) -> Option<&str> {
        self.party_identification_id.as_deref()
    }

    /// Returns `schemeID` of `cac:PartyIdentification/cbc:ID`.
    ///
    /// PHP equivalent: `PayeeParty::getPartyIdentificationSchemeId()`.
    #[must_use]
    pub fn party_identification_scheme_id(&self) -> Option<&str> {
        self.party_identification_scheme_id.as_deref()
    }

    /// Returns `cac:PartyName/cbc:Name`. PHP equivalent: `PayeeParty::getPartyName()`.
    #[must_use]
    pub fn party_name(&self) -> Option<&str> {
        self.party_name.as_deref()
    }

    /// Returns `cac:PartyLegalEntity/cbc:CompanyID`.
    ///
    /// PHP equivalent: `PayeeParty::getPartyLegalEntityCompanyId()`.
    #[must_use]
    pub fn party_legal_entity_company_id(&self) -> Option<&str> {
        self.party_legal_entity_company_id.as_deref()
    }

    /// Returns `schemeID` of `cac:PartyLegalEntity/cbc:CompanyID`.
    ///
    /// PHP equivalent: `PayeeParty::getPartyLegalEntityCompanySchemeId()`.
    #[must_use]
    pub fn party_legal_entity_company_scheme_id(&self) -> Option<&str> {
        self.party_legal_entity_company_scheme_id.as_deref()
    }
}
