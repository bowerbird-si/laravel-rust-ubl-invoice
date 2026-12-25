//! The order of what the port writes is the order of the UBL 2.1 schemas: `UBL-Invoice-2.1.xsd`,
//! `UBL-CreditNote-2.1.xsd`, `UBL-DebitNote-2.1.xsd` and `UBL-CommonAggregateComponents-2.1.xsd`
//! (OASIS UBL 2.1). PHP writes the document references of an invoice in another order, which the
//! invoice schema refuses.

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{fixtures_dir, load_fixture, write_case};
use serde_json::{Value, json};

/// Every element with children that the port writes, with the children its schema type allows, in
/// the order of the schema. A child followed by `*` may repeat; the others are written at most once.
const XSD_SEQUENCES: &[(&str, &str)] = &[
    (
        "Invoice",
        "cbc:UBLVersionID cbc:CustomizationID cbc:ProfileID cbc:ProfileExecutionID cbc:ID \
        cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:DueDate cbc:InvoiceTypeCode cbc:Note* \
        cbc:TaxPointDate cbc:DocumentCurrencyCode cbc:TaxCurrencyCode cbc:PricingCurrencyCode \
        cbc:PaymentCurrencyCode cbc:PaymentAlternativeCurrencyCode cbc:AccountingCostCode \
        cbc:AccountingCost cbc:LineCountNumeric cbc:BuyerReference cac:InvoicePeriod* cac:OrderReference \
        cac:BillingReference* cac:DespatchDocumentReference* cac:ReceiptDocumentReference* \
        cac:StatementDocumentReference* cac:OriginatorDocumentReference* cac:ContractDocumentReference* \
        cac:AdditionalDocumentReference* cac:ProjectReference* cac:Signature* \
        cac:AccountingSupplierParty cac:AccountingCustomerParty cac:PayeeParty cac:BuyerCustomerParty \
        cac:SellerSupplierParty cac:TaxRepresentativeParty cac:Delivery* cac:DeliveryTerms \
        cac:PaymentMeans* cac:PaymentTerms* cac:PrepaidPayment* cac:AllowanceCharge* cac:TaxExchangeRate \
        cac:PricingExchangeRate cac:PaymentExchangeRate cac:PaymentAlternativeExchangeRate cac:TaxTotal* \
        cac:WithholdingTaxTotal* cac:LegalMonetaryTotal cac:InvoiceLine*",
    ),
    (
        "CreditNote",
        "cbc:UBLVersionID cbc:CustomizationID cbc:ProfileID cbc:ProfileExecutionID cbc:ID \
        cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:TaxPointDate cbc:CreditNoteTypeCode \
        cbc:Note* cbc:DocumentCurrencyCode cbc:TaxCurrencyCode cbc:PricingCurrencyCode \
        cbc:PaymentCurrencyCode cbc:PaymentAlternativeCurrencyCode cbc:AccountingCostCode \
        cbc:AccountingCost cbc:LineCountNumeric cbc:BuyerReference cac:InvoicePeriod* \
        cac:DiscrepancyResponse* cac:OrderReference cac:BillingReference* cac:DespatchDocumentReference* \
        cac:ReceiptDocumentReference* cac:ContractDocumentReference* cac:AdditionalDocumentReference* \
        cac:StatementDocumentReference* cac:OriginatorDocumentReference* cac:Signature* \
        cac:AccountingSupplierParty cac:AccountingCustomerParty cac:PayeeParty cac:BuyerCustomerParty \
        cac:SellerSupplierParty cac:TaxRepresentativeParty cac:Delivery* cac:DeliveryTerms* \
        cac:PaymentMeans* cac:PaymentTerms* cac:TaxExchangeRate cac:PricingExchangeRate \
        cac:PaymentExchangeRate cac:PaymentAlternativeExchangeRate cac:AllowanceCharge* cac:TaxTotal* \
        cac:LegalMonetaryTotal cac:CreditNoteLine*",
    ),
    (
        "DebitNote",
        "cbc:UBLVersionID cbc:CustomizationID cbc:ProfileID cbc:ProfileExecutionID cbc:ID \
        cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:Note* cbc:TaxPointDate \
        cbc:DocumentCurrencyCode cbc:TaxCurrencyCode cbc:PricingCurrencyCode cbc:PaymentCurrencyCode \
        cbc:PaymentAlternativeCurrencyCode cbc:AccountingCostCode cbc:AccountingCost \
        cbc:LineCountNumeric cac:InvoicePeriod* cac:DiscrepancyResponse* cac:OrderReference \
        cac:BillingReference* cac:DespatchDocumentReference* cac:ReceiptDocumentReference* \
        cac:StatementDocumentReference* cac:ContractDocumentReference* cac:AdditionalDocumentReference* \
        cac:Signature* cac:AccountingSupplierParty cac:AccountingCustomerParty cac:PayeeParty \
        cac:BuyerCustomerParty cac:SellerSupplierParty cac:TaxRepresentativeParty cac:PrepaidPayment* \
        cac:AllowanceCharge* cac:Delivery* cac:DeliveryTerms* cac:PaymentMeans* cac:PaymentTerms* \
        cac:TaxExchangeRate cac:PricingExchangeRate cac:PaymentExchangeRate \
        cac:PaymentAlternativeExchangeRate cac:TaxTotal* cac:RequestedMonetaryTotal cac:DebitNoteLine*",
    ),
    (
        "cac:AccountingContact",
        "cbc:ID cbc:Name cbc:Telephone cbc:Telefax cbc:ElectronicMail cbc:Note* cac:OtherCommunication*",
    ),
    (
        "cac:AccountingCustomerParty",
        "cbc:CustomerAssignedAccountID cbc:SupplierAssignedAccountID cbc:AdditionalAccountID* cac:Party \
        cac:DeliveryContact cac:AccountingContact cac:BuyerContact",
    ),
    (
        "cac:AccountingSupplierParty",
        "cbc:CustomerAssignedAccountID cbc:AdditionalAccountID* cbc:DataSendingCapability cac:Party \
        cac:DespatchContact cac:AccountingContact cac:SellerContact",
    ),
    (
        "cac:AdditionalDocumentReference",
        "cbc:ID cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:DocumentTypeCode \
        cbc:DocumentType cbc:XPath* cbc:LanguageID cbc:LocaleCode cbc:VersionID cbc:DocumentStatusCode \
        cbc:DocumentDescription* cac:Attachment cac:ValidityPeriod cac:IssuerParty \
        cac:ResultOfVerification",
    ),
    (
        "cac:AdditionalItemProperty",
        "cbc:ID cbc:Name cbc:NameCode cbc:TestMethod cbc:Value cbc:ValueQuantity cbc:ValueQualifier* \
        cbc:ImportanceCode cbc:ListValue* cac:UsabilityPeriod cac:ItemPropertyGroup* cac:RangeDimension \
        cac:ItemPropertyRange",
    ),
    (
        "cac:Address",
        "cbc:ID cbc:AddressTypeCode cbc:AddressFormatCode cbc:Postbox cbc:Floor cbc:Room cbc:StreetName \
        cbc:AdditionalStreetName cbc:BlockName cbc:BuildingName cbc:BuildingNumber cbc:InhouseMail \
        cbc:Department cbc:MarkAttention cbc:MarkCare cbc:PlotIdentification cbc:CitySubdivisionName \
        cbc:CityName cbc:PostalZone cbc:CountrySubentity cbc:CountrySubentityCode cbc:Region \
        cbc:District cbc:TimezoneOffset cac:AddressLine* cac:Country cac:LocationCoordinate*",
    ),
    ("cac:AddressLine", "cbc:Line"),
    (
        "cac:AllowanceCharge",
        "cbc:ID cbc:ChargeIndicator cbc:AllowanceChargeReasonCode cbc:AllowanceChargeReason* \
        cbc:MultiplierFactorNumeric cbc:PrepaidIndicator cbc:SequenceNumeric cbc:Amount cbc:BaseAmount \
        cbc:AccountingCostCode cbc:AccountingCost cbc:PerUnitAmount cac:TaxCategory* cac:TaxTotal \
        cac:PaymentMeans*",
    ),
    (
        "cac:Attachment",
        "cbc:EmbeddedDocumentBinaryObject cac:ExternalReference",
    ),
    (
        "cac:BillingReference",
        "cac:InvoiceDocumentReference cac:SelfBilledInvoiceDocumentReference \
        cac:CreditNoteDocumentReference cac:SelfBilledCreditNoteDocumentReference \
        cac:DebitNoteDocumentReference cac:ReminderDocumentReference cac:AdditionalDocumentReference \
        cac:BillingReferenceLine*",
    ),
    (
        "cac:BuyersItemIdentification",
        "cbc:ID cbc:ExtendedID cbc:BarcodeSymbologyID cac:PhysicalAttribute* cac:MeasurementDimension* \
        cac:IssuerParty",
    ),
    (
        "cac:ClassifiedTaxCategory",
        "cbc:ID cbc:Name cbc:Percent cbc:BaseUnitMeasure cbc:PerUnitAmount cbc:TaxExemptionReasonCode \
        cbc:TaxExemptionReason* cbc:TierRange cbc:TierRatePercent cac:TaxScheme",
    ),
    (
        "cac:CommodityClassification",
        "cbc:NatureCode cbc:CargoTypeCode cbc:CommodityCode cbc:ItemClassificationCode",
    ),
    (
        "cac:Contact",
        "cbc:ID cbc:Name cbc:Telephone cbc:Telefax cbc:ElectronicMail cbc:Note* cac:OtherCommunication*",
    ),
    (
        "cac:ContractDocumentReference",
        "cbc:ID cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:DocumentTypeCode \
        cbc:DocumentType cbc:XPath* cbc:LanguageID cbc:LocaleCode cbc:VersionID cbc:DocumentStatusCode \
        cbc:DocumentDescription* cac:Attachment cac:ValidityPeriod cac:IssuerParty \
        cac:ResultOfVerification",
    ),
    ("cac:Country", "cbc:IdentificationCode cbc:Name"),
    (
        "cac:CreditNoteLine",
        "cbc:ID cbc:UUID cbc:Note* cbc:CreditedQuantity cbc:LineExtensionAmount cbc:TaxPointDate \
        cbc:AccountingCostCode cbc:AccountingCost cbc:PaymentPurposeCode cbc:FreeOfChargeIndicator \
        cac:InvoicePeriod* cac:OrderLineReference* cac:DiscrepancyResponse* cac:DespatchLineReference* \
        cac:ReceiptLineReference* cac:BillingReference* cac:DocumentReference* cac:PricingReference \
        cac:OriginatorParty cac:Delivery* cac:PaymentTerms* cac:TaxTotal* cac:AllowanceCharge* cac:Item \
        cac:Price cac:DeliveryTerms* cac:SubCreditNoteLine* cac:ItemPriceExtension",
    ),
    (
        "cac:DebitNoteLine",
        "cbc:ID cbc:UUID cbc:Note* cbc:DebitedQuantity cbc:LineExtensionAmount cbc:TaxPointDate \
        cbc:AccountingCostCode cbc:AccountingCost cbc:PaymentPurposeCode cac:DiscrepancyResponse* \
        cac:DespatchLineReference* cac:ReceiptLineReference* cac:BillingReference* \
        cac:DocumentReference* cac:PricingReference cac:Delivery* cac:TaxTotal* cac:AllowanceCharge* \
        cac:Item cac:Price cac:SubDebitNoteLine*",
    ),
    (
        "cac:Delivery",
        "cbc:ID cbc:Quantity cbc:MinimumQuantity cbc:MaximumQuantity cbc:ActualDeliveryDate \
        cbc:ActualDeliveryTime cbc:LatestDeliveryDate cbc:LatestDeliveryTime cbc:ReleaseID \
        cbc:TrackingID cac:DeliveryAddress cac:DeliveryLocation cac:AlternativeDeliveryLocation \
        cac:RequestedDeliveryPeriod cac:PromisedDeliveryPeriod cac:EstimatedDeliveryPeriod \
        cac:CarrierParty cac:DeliveryParty cac:NotifyParty* cac:Despatch cac:DeliveryTerms* \
        cac:MinimumDeliveryUnit cac:MaximumDeliveryUnit cac:Shipment",
    ),
    (
        "cac:DeliveryLocation",
        "cbc:ID cbc:Description* cbc:Conditions* cbc:CountrySubentity cbc:CountrySubentityCode \
        cbc:LocationTypeCode cbc:InformationURI cbc:Name cac:ValidityPeriod* cac:Address \
        cac:SubsidiaryLocation* cac:LocationCoordinate*",
    ),
    (
        "cac:DeliveryParty",
        "cbc:MarkCareIndicator cbc:MarkAttentionIndicator cbc:WebsiteURI cbc:LogoReferenceID \
        cbc:EndpointID cbc:IndustryClassificationCode cac:PartyIdentification* cac:PartyName* \
        cac:Language cac:PostalAddress cac:PhysicalLocation cac:PartyTaxScheme* cac:PartyLegalEntity* \
        cac:Contact cac:Person* cac:AgentParty cac:ServiceProviderParty* cac:PowerOfAttorney* \
        cac:FinancialAccount",
    ),
    (
        "cac:DespatchDocumentReference",
        "cbc:ID cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:DocumentTypeCode \
        cbc:DocumentType cbc:XPath* cbc:LanguageID cbc:LocaleCode cbc:VersionID cbc:DocumentStatusCode \
        cbc:DocumentDescription* cac:Attachment cac:ValidityPeriod cac:IssuerParty \
        cac:ResultOfVerification",
    ),
    (
        "cac:ExternalReference",
        "cbc:URI cbc:DocumentHash cbc:HashAlgorithmMethod cbc:ExpiryDate cbc:ExpiryTime cbc:MimeCode \
        cbc:FormatCode cbc:EncodingCode cbc:CharacterSetCode cbc:FileName cbc:Description*",
    ),
    (
        "cac:FinancialInstitutionBranch",
        "cbc:ID cbc:Name cac:FinancialInstitution cac:Address",
    ),
    (
        "cac:InvoiceDocumentReference",
        "cbc:ID cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:DocumentTypeCode \
        cbc:DocumentType cbc:XPath* cbc:LanguageID cbc:LocaleCode cbc:VersionID cbc:DocumentStatusCode \
        cbc:DocumentDescription* cac:Attachment cac:ValidityPeriod cac:IssuerParty \
        cac:ResultOfVerification",
    ),
    (
        "cac:InvoiceLine",
        "cbc:ID cbc:UUID cbc:Note* cbc:InvoicedQuantity cbc:LineExtensionAmount cbc:TaxPointDate \
        cbc:AccountingCostCode cbc:AccountingCost cbc:PaymentPurposeCode cbc:FreeOfChargeIndicator \
        cac:InvoicePeriod* cac:OrderLineReference* cac:DespatchLineReference* cac:ReceiptLineReference* \
        cac:BillingReference* cac:DocumentReference* cac:PricingReference cac:OriginatorParty \
        cac:Delivery* cac:PaymentTerms* cac:AllowanceCharge* cac:TaxTotal* cac:WithholdingTaxTotal* \
        cac:Item cac:Price cac:DeliveryTerms cac:SubInvoiceLine* cac:ItemPriceExtension",
    ),
    (
        "cac:InvoicePeriod",
        "cbc:StartDate cbc:StartTime cbc:EndDate cbc:EndTime cbc:DurationMeasure cbc:DescriptionCode* \
        cbc:Description*",
    ),
    (
        "cac:Item",
        "cbc:Description* cbc:PackQuantity cbc:PackSizeNumeric cbc:CatalogueIndicator cbc:Name \
        cbc:HazardousRiskIndicator cbc:AdditionalInformation* cbc:Keyword* cbc:BrandName* cbc:ModelName* \
        cac:BuyersItemIdentification cac:SellersItemIdentification cac:ManufacturersItemIdentification* \
        cac:StandardItemIdentification cac:CatalogueItemIdentification cac:AdditionalItemIdentification* \
        cac:CatalogueDocumentReference cac:ItemSpecificationDocumentReference* cac:OriginCountry \
        cac:CommodityClassification* cac:TransactionConditions* cac:HazardousItem* \
        cac:ClassifiedTaxCategory* cac:AdditionalItemProperty* cac:ManufacturerParty* \
        cac:InformationContentProviderParty cac:OriginAddress* cac:ItemInstance* cac:Certificate* \
        cac:Dimension*",
    ),
    (
        "cac:LegalMonetaryTotal",
        "cbc:LineExtensionAmount cbc:TaxExclusiveAmount cbc:TaxInclusiveAmount cbc:AllowanceTotalAmount \
        cbc:ChargeTotalAmount cbc:PrepaidAmount cbc:PayableRoundingAmount cbc:PayableAmount \
        cbc:PayableAlternativeAmount",
    ),
    (
        "cac:OrderLineReference",
        "cbc:LineID cbc:SalesOrderLineID cbc:UUID cbc:LineStatusCode cac:OrderReference",
    ),
    (
        "cac:OrderReference",
        "cbc:ID cbc:SalesOrderID cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime \
        cbc:CustomerReference cbc:OrderTypeCode cac:DocumentReference",
    ),
    ("cac:OriginCountry", "cbc:IdentificationCode cbc:Name"),
    (
        "cac:OriginatorDocumentReference",
        "cbc:ID cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:DocumentTypeCode \
        cbc:DocumentType cbc:XPath* cbc:LanguageID cbc:LocaleCode cbc:VersionID cbc:DocumentStatusCode \
        cbc:DocumentDescription* cac:Attachment cac:ValidityPeriod cac:IssuerParty \
        cac:ResultOfVerification",
    ),
    (
        "cac:Party",
        "cbc:MarkCareIndicator cbc:MarkAttentionIndicator cbc:WebsiteURI cbc:LogoReferenceID \
        cbc:EndpointID cbc:IndustryClassificationCode cac:PartyIdentification* cac:PartyName* \
        cac:Language cac:PostalAddress cac:PhysicalLocation cac:PartyTaxScheme* cac:PartyLegalEntity* \
        cac:Contact cac:Person* cac:AgentParty cac:ServiceProviderParty* cac:PowerOfAttorney* \
        cac:FinancialAccount",
    ),
    ("cac:PartyIdentification", "cbc:ID"),
    (
        "cac:PartyLegalEntity",
        "cbc:RegistrationName cbc:CompanyID cbc:RegistrationDate cbc:RegistrationExpirationDate \
        cbc:CompanyLegalFormCode cbc:CompanyLegalForm cbc:SoleProprietorshipIndicator \
        cbc:CompanyLiquidationStatusCode cbc:CorporateStockAmount cbc:FullyPaidSharesIndicator \
        cac:RegistrationAddress cac:CorporateRegistrationScheme cac:HeadOfficeParty \
        cac:ShareholderParty*",
    ),
    ("cac:PartyName", "cbc:Name"),
    (
        "cac:PartyTaxScheme",
        "cbc:RegistrationName cbc:CompanyID cbc:TaxLevelCode cbc:ExemptionReasonCode cbc:ExemptionReason* \
        cac:RegistrationAddress cac:TaxScheme",
    ),
    (
        "cac:PayeeFinancialAccount",
        "cbc:ID cbc:Name cbc:AliasName cbc:AccountTypeCode cbc:AccountFormatCode cbc:CurrencyCode \
        cbc:PaymentNote* cac:FinancialInstitutionBranch cac:Country",
    ),
    (
        "cac:PayeeParty",
        "cbc:MarkCareIndicator cbc:MarkAttentionIndicator cbc:WebsiteURI cbc:LogoReferenceID \
        cbc:EndpointID cbc:IndustryClassificationCode cac:PartyIdentification* cac:PartyName* \
        cac:Language cac:PostalAddress cac:PhysicalLocation cac:PartyTaxScheme* cac:PartyLegalEntity* \
        cac:Contact cac:Person* cac:AgentParty cac:ServiceProviderParty* cac:PowerOfAttorney* \
        cac:FinancialAccount",
    ),
    (
        "cac:PayerFinancialAccount",
        "cbc:ID cbc:Name cbc:AliasName cbc:AccountTypeCode cbc:AccountFormatCode cbc:CurrencyCode \
        cbc:PaymentNote* cac:FinancialInstitutionBranch cac:Country",
    ),
    (
        "cac:PaymentMandate",
        "cbc:ID cbc:MandateTypeCode cbc:MaximumPaymentInstructionsNumeric cbc:MaximumPaidAmount \
        cbc:SignatureID cac:PayerParty cac:PayerFinancialAccount cac:ValidityPeriod \
        cac:PaymentReversalPeriod cac:Clause*",
    ),
    (
        "cac:PaymentMeans",
        "cbc:ID cbc:PaymentMeansCode cbc:PaymentDueDate cbc:PaymentChannelCode cbc:InstructionID \
        cbc:InstructionNote* cbc:PaymentID* cac:CardAccount cac:PayerFinancialAccount \
        cac:PayeeFinancialAccount cac:CreditAccount cac:PaymentMandate cac:TradeFinancing",
    ),
    (
        "cac:PaymentTerms",
        "cbc:ID cbc:PaymentMeansID* cbc:PrepaidPaymentReferenceID cbc:Note* cbc:ReferenceEventCode \
        cbc:SettlementDiscountPercent cbc:PenaltySurchargePercent cbc:PaymentPercent cbc:Amount \
        cbc:SettlementDiscountAmount cbc:PenaltyAmount cbc:PaymentTermsDetailsURI cbc:PaymentDueDate \
        cbc:InstallmentDueDate cbc:InvoicingPartyReference cac:SettlementPeriod cac:PenaltyPeriod \
        cac:ExchangeRate cac:ValidityPeriod",
    ),
    (
        "cac:PhysicalLocation",
        "cbc:ID cbc:Description* cbc:Conditions* cbc:CountrySubentity cbc:CountrySubentityCode \
        cbc:LocationTypeCode cbc:InformationURI cbc:Name cac:ValidityPeriod* cac:Address \
        cac:SubsidiaryLocation* cac:LocationCoordinate*",
    ),
    (
        "cac:PostalAddress",
        "cbc:ID cbc:AddressTypeCode cbc:AddressFormatCode cbc:Postbox cbc:Floor cbc:Room cbc:StreetName \
        cbc:AdditionalStreetName cbc:BlockName cbc:BuildingName cbc:BuildingNumber cbc:InhouseMail \
        cbc:Department cbc:MarkAttention cbc:MarkCare cbc:PlotIdentification cbc:CitySubdivisionName \
        cbc:CityName cbc:PostalZone cbc:CountrySubentity cbc:CountrySubentityCode cbc:Region \
        cbc:District cbc:TimezoneOffset cac:AddressLine* cac:Country cac:LocationCoordinate*",
    ),
    (
        "cac:Price",
        "cbc:PriceAmount cbc:BaseQuantity cbc:PriceChangeReason* cbc:PriceTypeCode cbc:PriceType \
        cbc:OrderableUnitFactorRate cac:ValidityPeriod* cac:PriceList cac:AllowanceCharge* \
        cac:PricingExchangeRate",
    ),
    (
        "cac:ProjectReference",
        "cbc:ID cbc:UUID cbc:IssueDate cac:WorkPhaseReference*",
    ),
    (
        "cac:ReceiptDocumentReference",
        "cbc:ID cbc:CopyIndicator cbc:UUID cbc:IssueDate cbc:IssueTime cbc:DocumentTypeCode \
        cbc:DocumentType cbc:XPath* cbc:LanguageID cbc:LocaleCode cbc:VersionID cbc:DocumentStatusCode \
        cbc:DocumentDescription* cac:Attachment cac:ValidityPeriod cac:IssuerParty \
        cac:ResultOfVerification",
    ),
    (
        "cac:RequestedMonetaryTotal",
        "cbc:LineExtensionAmount cbc:TaxExclusiveAmount cbc:TaxInclusiveAmount cbc:AllowanceTotalAmount \
        cbc:ChargeTotalAmount cbc:PrepaidAmount cbc:PayableRoundingAmount cbc:PayableAmount \
        cbc:PayableAlternativeAmount",
    ),
    (
        "cac:SellersItemIdentification",
        "cbc:ID cbc:ExtendedID cbc:BarcodeSymbologyID cac:PhysicalAttribute* cac:MeasurementDimension* \
        cac:IssuerParty",
    ),
    (
        "cac:SettlementPeriod",
        "cbc:StartDate cbc:StartTime cbc:EndDate cbc:EndTime cbc:DurationMeasure cbc:DescriptionCode* \
        cbc:Description*",
    ),
    (
        "cac:StandardItemIdentification",
        "cbc:ID cbc:ExtendedID cbc:BarcodeSymbologyID cac:PhysicalAttribute* cac:MeasurementDimension* \
        cac:IssuerParty",
    ),
    (
        "cac:TaxCategory",
        "cbc:ID cbc:Name cbc:Percent cbc:BaseUnitMeasure cbc:PerUnitAmount cbc:TaxExemptionReasonCode \
        cbc:TaxExemptionReason* cbc:TierRange cbc:TierRatePercent cac:TaxScheme",
    ),
    (
        "cac:TaxScheme",
        "cbc:ID cbc:Name cbc:TaxTypeCode cbc:CurrencyCode cac:JurisdictionRegionAddress*",
    ),
    (
        "cac:TaxSubtotal",
        "cbc:TaxableAmount cbc:TaxAmount cbc:CalculationSequenceNumeric cbc:TransactionCurrencyTaxAmount \
        cbc:Percent cbc:BaseUnitMeasure cbc:PerUnitAmount cbc:TierRange cbc:TierRatePercent \
        cac:TaxCategory",
    ),
    (
        "cac:TaxTotal",
        "cbc:TaxAmount cbc:RoundingAmount cbc:TaxEvidenceIndicator cbc:TaxIncludedIndicator \
        cac:TaxSubtotal*",
    ),
];

/// The target namespaces of the document schemas, each the default namespace of its document.
const DOCUMENT_NAMESPACES: [(&str, &str); 3] = [
    (
        "Invoice",
        "urn:oasis:names:specification:ubl:schema:xsd:Invoice-2",
    ),
    (
        "CreditNote",
        "urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2",
    ),
    (
        "DebitNote",
        "urn:oasis:names:specification:ubl:schema:xsd:DebitNote-2",
    ),
];
/// The target namespaces of the two component schemas, with the prefixes bound to them.
const COMPONENT_NAMESPACES: [(&str, &str); 2] = [
    (
        "cbc",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2",
    ),
    (
        "cac",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2",
    ),
];

fn sequence_of(name: &str) -> Option<Vec<&'static str>> {
    XSD_SEQUENCES
        .iter()
        .find(|(element, _)| *element == name)
        .map(|(_, sequence)| sequence.split(' ').collect())
}

/// Where the schema has a child under an element: the sequence of the element and the place of the
/// child in it.
fn child_position(parent: &str, child: &str) -> Option<(Vec<&'static str>, usize)> {
    let sequence = sequence_of(parent)?;
    let index = sequence
        .iter()
        .position(|allowed| allowed.trim_end_matches('*') == child)?;
    Some((sequence, index))
}

/// An element that is open, with for each child written so far where the schema has it.
struct Open {
    name: String,
    children: Vec<(usize, String)>,
}

/// Walks a document and returns what is wrong with the order, the number and the namespace of its
/// elements, and the elements of the table that it has.
fn check(xml: &str, root: &str) -> (Vec<String>, BTreeSet<String>) {
    let mut errors = Vec::new();
    let mut found = BTreeSet::new();
    let mut open: Vec<Open> = Vec::new();
    let mut expected: BTreeMap<String, &str> = BTreeMap::new();
    expected.insert(
        "xmlns".to_owned(),
        DOCUMENT_NAMESPACES
            .iter()
            .find(|(kind, _)| *kind == root)
            .expect("a document kind")
            .1,
    );
    for (prefix, namespace) in COMPONENT_NAMESPACES {
        expected.insert(format!("xmlns:{prefix}"), namespace);
    }

    let mut rest = xml;
    let mut started = false;
    while let Some(start) = rest.find('<') {
        let end = start + rest[start..].find('>').expect("a tag ends");
        let token = &rest[start + 1..end];
        rest = &rest[end + 1..];
        if token.starts_with('?') {
            continue;
        }

        if let Some(name) = token.strip_prefix('/') {
            let frame = open.pop().unwrap_or_else(|| panic!("</{name}> closes nothing"));
            if frame.name != name {
                errors.push(format!("</{name}> closes <{}>", frame.name));
            }
            continue;
        }

        let empty = token.ends_with('/');
        let words: Vec<&str> = token.split_whitespace().collect();
        let name = words[0].trim_end_matches('/');
        if open.is_empty() {
            if started || name != root {
                errors.push(format!("the document starts with <{name}> and not with <{root}>"));
            }
            started = true;
            let declared: BTreeMap<String, &str> = words[1..]
                .iter()
                .filter_map(|word| word.trim_end_matches('/').split_once('='))
                .filter(|(name, _)| name.starts_with("xmlns"))
                .map(|(name, value)| ((*name).to_owned(), value.trim_matches('"')))
                .collect();
            if declared != expected {
                errors.push(format!("the root declares {declared:?} and not {expected:?}"));
            }
        } else {
            let parent = open.last_mut().expect("an open element");
            found.insert(parent.name.clone());
            let Some((sequence, index)) = child_position(&parent.name, name) else {
                if sequence_of(&parent.name).is_some() {
                    errors.push(format!(
                        "<{name}> is not a child of <{}> in the schema",
                        parent.name
                    ));
                } else {
                    errors.push(format!(
                        "<{name}> is written under <{}>, which has no element children in the schema",
                        parent.name
                    ));
                }
                open.push(Open {
                    name: name.to_owned(),
                    children: Vec::new(),
                });
                continue;
            };
            if parent.children.last().is_some_and(|&(last, _)| index < last) {
                errors.push(format!(
                    "<{name}> comes after <{}> in the document and before it in the schema",
                    parent.children.last().expect("a child").1
                ));
            }
            if !sequence[index].ends_with('*') && parent.children.iter().any(|(_, child)| child == name) {
                errors.push(format!(
                    "<{name}> is written more than once under <{}>",
                    parent.name
                ));
            }
            parent.children.push((index, name.to_owned()));
        }

        if !empty {
            open.push(Open {
                name: name.to_owned(),
                children: Vec::new(),
            });
        }
    }
    if !open.is_empty() {
        errors.push(format!("{} elements are not closed", open.len()));
    }
    (errors, found)
}

/// Puts a document into another one: every field both have is kept once and every list has the
/// entries of both; of two different single values the first one stays.
fn merge(into: &mut Value, from: &Value) {
    match (into, from) {
        (Value::Object(target), Value::Object(source)) => {
            for (key, value) in source {
                match target.get_mut(key) {
                    None => {
                        target.insert(key.clone(), value.clone());
                    }
                    Some(there) => merge(there, value),
                }
            }
        }
        (Value::Array(target), Value::Array(source)) => target.extend(source.iter().cloned()),
        (there, value) if there.is_null() || there.as_str() == Some("") => *there = value.clone(),
        _ => {}
    }
}

/// The document as a credit note or a debit note: its lines under the name the note takes them
/// under. A debit note line has no invoice period and no order line reference in the schema, so a
/// debit note goes without them.
fn as_note(document: &Value, note: &str) -> Value {
    let mut lines = Vec::new();
    for lines_of in ["invoice_lines", "credit_note_lines", "debit_note_lines"] {
        if let Some(more) = document.get(lines_of).and_then(Value::as_array) {
            lines.extend(more.iter().cloned());
        }
    }
    if note == "debit_note" {
        for line in lines.iter_mut().filter_map(Value::as_object_mut) {
            line.remove("invoice_period");
            line.remove("order_line_reference");
        }
    }
    let mut document = document.clone();
    document
        .as_object_mut()
        .expect("a document")
        .insert(format!("{note}_lines"), Value::Array(lines));
    document
}

/// Every write case of the fixtures as the three kinds of document, and all of them in one document
/// that has every field a case sets, as each kind.
fn documents() -> Vec<(String, &'static str, String)> {
    let fixture = load_fixture("write.json");
    let assets = fixtures_dir().join("assets");
    let cases = fixture["cases"].as_array().expect("cases array");
    let mut all = json!({});
    for case in cases {
        merge(&mut all, &case["input"]["document"]);
    }
    // A source with a kind is written as that kind only.
    let sources: Vec<(&str, &str, Value)> = [
        ("every write case in one document", "", all.clone()),
        (
            "every write case in one document",
            "credit_note",
            as_note(&all, "credit_note"),
        ),
        (
            "every write case in one document",
            "debit_note",
            as_note(&all, "debit_note"),
        ),
    ]
    .into_iter()
    .chain(cases.iter().map(|case| {
        (
            case["id"].as_str().expect("case id"),
            "",
            case["input"]["document"].clone(),
        )
    }))
    .collect();

    let mut documents = Vec::new();
    for (label, only, document) in sources {
        for kind in ["invoice", "credit_note", "debit_note"] {
            if !only.is_empty() && only != kind {
                continue;
            }
            let document = if kind == "invoice" {
                document.clone()
            } else {
                as_note(&document, kind)
            };
            let input = json!({ "document": document, "currency_id": "EUR" });
            // What the port refuses is the business of the write conformance test.
            if let Ok(xml) = write_case(&format!("write.{kind}"), &input, &assets) {
                let root = match kind {
                    "invoice" => "Invoice",
                    "credit_note" => "CreditNote",
                    _ => "DebitNote",
                };
                documents.push((label.to_owned(), root, xml));
            }
        }
    }
    documents
}

#[test]
fn elements_follow_the_xsd_sequences() {
    let mut found = BTreeSet::new();
    let mut errors = Vec::new();
    for (label, root, xml) in documents() {
        let (wrong, seen) = check(&xml, root);
        found.extend(seen);
        errors.extend(
            wrong
                .into_iter()
                .map(|error| format!("{label} as {root}: {error}")),
        );
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    let table: BTreeSet<String> = XSD_SEQUENCES
        .iter()
        .map(|(element, _)| (*element).to_owned())
        .collect();
    let unchecked: Vec<&str> = table.difference(&found).map(String::as_str).collect();
    assert!(
        unchecked.is_empty(),
        "no document of the write cases has {}",
        unchecked.join(", ")
    );
}
