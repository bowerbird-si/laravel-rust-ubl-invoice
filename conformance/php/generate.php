<?php

declare(strict_types=1);

/**
 * Conformance fixture generator for num-num/ubl-invoice v2.4.1.
 *
 * Runs every case in ../cases/*.json through the pinned PHP package and writes
 * deterministic JSON fixtures to ../fixtures/.
 */

require __DIR__ . '/vendor/autoload.php';

use Carbon\Carbon;
use NumNum\UBL\AccountingParty;
use NumNum\UBL\AdditionalDocumentReference;
use NumNum\UBL\AdditionalItemProperty;
use NumNum\UBL\Address;
use NumNum\UBL\AddressLine;
use NumNum\UBL\AllowanceCharge;
use NumNum\UBL\Attachment;
use NumNum\UBL\BillingReference;
use NumNum\UBL\ClassifiedTaxCategory;
use NumNum\UBL\CommodityClassification;
use NumNum\UBL\Contact;
use NumNum\UBL\ContractDocumentReference;
use NumNum\UBL\Country;
use NumNum\UBL\CreditNote;
use NumNum\UBL\CreditNoteLine;
use NumNum\UBL\DebitNote;
use NumNum\UBL\DebitNoteLine;
use NumNum\UBL\Delivery;
use NumNum\UBL\DespatchDocumentReference;
use NumNum\UBL\EASCode;
use NumNum\UBL\FinancialInstitutionBranch;
use NumNum\UBL\Generator;
use NumNum\UBL\ICDCode;
use NumNum\UBL\Invoice;
use NumNum\UBL\InvoiceDocumentReference;
use NumNum\UBL\InvoiceLine;
use NumNum\UBL\InvoicePeriod;
use NumNum\UBL\InvoiceTypeCode;
use NumNum\UBL\Item;
use NumNum\UBL\LegalEntity;
use NumNum\UBL\LegalMonetaryTotal;
use NumNum\UBL\NumberFormatter;
use NumNum\UBL\OrderLineReference;
use NumNum\UBL\OrderReference;
use NumNum\UBL\OriginatorDocumentReference;
use NumNum\UBL\Party;
use NumNum\UBL\PartyTaxScheme;
use NumNum\UBL\PayeeFinancialAccount;
use NumNum\UBL\PayeeParty;
use NumNum\UBL\PaymentMandate;
use NumNum\UBL\PaymentMeans;
use NumNum\UBL\PaymentTerms;
use NumNum\UBL\Price;
use NumNum\UBL\ProjectReference;
use NumNum\UBL\Reader;
use NumNum\UBL\ReceiptDocumentReference;
use NumNum\UBL\Schema;
use NumNum\UBL\SettlementPeriod;
use NumNum\UBL\TaxCategory;
use NumNum\UBL\TaxScheme;
use NumNum\UBL\TaxSubTotal;
use NumNum\UBL\TaxTotal;
use NumNum\UBL\UNCL4461;
use NumNum\UBL\UNCL5305;
use NumNum\UBL\UnitCode;
use NumNum\UBL\VatExemptionCode;

date_default_timezone_set('UTC');
Carbon::setTestNow(Carbon::create(2026, 1, 15, 10, 30, 0, 'UTC'));

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
$assetsDir = $outDir . '/assets';

@mkdir($outDir, 0o755, true);
@mkdir($assetsDir, 0o755, true);

// Write deterministic synthetic minimal PDF asset for Attachment::filePath cases.
$syntheticPdfBytes = "%PDF-1.4\n1 0 obj<</Type/Catalog>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n";
file_put_contents($assetsDir . '/sample-synthetic.pdf', $syntheticPdfBytes);

$installed = json_decode(
    (string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'),
    true,
    flags: JSON_THROW_ON_ERROR
);
$packages = [];
foreach ($installed['packages'] ?? $installed as $package) {
    if (in_array($package['name'], ['num-num/ubl-invoice', 'sabre/xml', 'nesbot/carbon', 'doctrine/collections'], true)) {
        $packages[$package['name']] = $package['version'];
    }
}
ksort($packages);

$generatedBy = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $packages,
];

// Clean stale group JSON files.
foreach (glob($outDir . '/*.json') ?: [] as $oldJson) {
    unlink($oldJson);
}

// Process in fixed order so write cases run before read cases that reference them.
$groupOrder = ['codelists', 'number_formatter', 'decimal', 'validation', 'write', 'read'];

// The groups that hold no behaviour of the PHP package but a reference model the two ports share,
// written with PHP's strings and integers: design vectors in the sense of the kit's parity contract.
$designGroups = ['decimal'];
$generatedWriteXml = [];
$manifestFiles = [];
$totalCases = 0;

foreach ($groupOrder as $group) {
    $file = $casesDir . '/' . $group . '.json';
    $spec = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $outCases = [];

    foreach ($spec['cases'] as $case) {
        $expected = dispatchCase($case, $assetsDir, $generatedWriteXml);
        if (str_starts_with((string) $case['op'], 'write.') && ($expected['status'] ?? null) === 'ok') {
            $generatedWriteXml[(string) $case['id']] = (string) $expected['xml'];
        }
        $entry = [
            'id' => $case['id'],
            'ability' => $case['ability'],
            'op' => $case['op'],
            'input' => $case['input'] ?? new stdClass(),
            'expected' => $expected,
        ];
        if ($case['op'] === 'read.from_write_case') {
            $writeId = (string) $case['input']['write_case_id'];
            $entry['xml'] = $generatedWriteXml[$writeId];
        }
        if (isset($case['notes'])) {
            $entry['notes'] = $case['notes'];
        }
        $outCases[] = $entry;
    }

    $fixture = [
        'generated_by' => $generatedBy,
        'group' => $group,
        'cases' => $outCases,
    ];

    $json = json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n";
    file_put_contents($outDir . '/' . $group . '.json', $json);

    $manifestFiles[$group . '.json'] = count($outCases);
    if (!in_array($group, $designGroups, true)) {
        $totalCases += count($outCases);
    }
}

ksort($manifestFiles);
$manifest = [
    'format_version' => 1,
    'generated_by' => $generatedBy,
    'assets' => ['sample-synthetic.pdf'],
    'design' => $designGroups,
    'files' => $manifestFiles,
    'total_cases' => $totalCases,
];

file_put_contents(
    $outDir . '/manifest.json',
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n"
);

function parseDate(string $ymd): DateTime
{
    return new DateTime($ymd . ' 00:00:00', new DateTimeZone('UTC'));
}

function parseTime(string $hms): DateTime
{
    return new DateTime('2026-01-15 ' . $hms, new DateTimeZone('UTC'));
}

/** @param array<string, mixed> $d */
function buildCountry(array $d): Country
{
    $c = new Country();
    if (array_key_exists('identification_code', $d)) {
        $c->setIdentificationCode($d['identification_code']);
    }
    if (array_key_exists('list_id', $d)) {
        $c->setListId($d['list_id']);
    }
    return $c;
}

/** @param array<string, mixed> $d */
function buildAddress(array $d): Address
{
    $a = new Address();
    if (isset($d['street_name'])) {
        $a->setStreetName($d['street_name']);
    }
    if (isset($d['additional_street_name'])) {
        $a->setAdditionalStreetName($d['additional_street_name']);
    }
    if (isset($d['building_number'])) {
        $a->setBuildingNumber($d['building_number']);
    }
    if (isset($d['city_name'])) {
        $a->setCityName($d['city_name']);
    }
    if (isset($d['postal_zone'])) {
        $a->setPostalZone($d['postal_zone']);
    }
    if (isset($d['country_subentity'])) {
        $a->setCountrySubentity($d['country_subentity']);
    }
    if (isset($d['address_lines'])) {
        $lines = [];
        foreach ($d['address_lines'] as $l) {
            $al = new AddressLine();
            if (array_key_exists('line', $l)) {
                $al->setLine($l['line']);
            }
            $lines[] = $al;
        }
        $a->setAddressLines($lines);
    }
    if (isset($d['country'])) {
        $a->setCountry(buildCountry($d['country']));
    }
    return $a;
}

/** @param array<string, mixed> $d */
function buildContact(array $d): Contact
{
    $c = new Contact();
    if (isset($d['id'])) {
        $c->setId($d['id']);
    }
    if (isset($d['name'])) {
        $c->setName($d['name']);
    }
    if (isset($d['telephone'])) {
        $c->setTelephone($d['telephone']);
    }
    if (isset($d['telefax'])) {
        $c->setTelefax($d['telefax']);
    }
    if (isset($d['electronic_mail'])) {
        $c->setElectronicMail($d['electronic_mail']);
    }
    return $c;
}

/** @param array<string, mixed> $d */
function buildTaxScheme(array $d): TaxScheme
{
    $ts = new TaxScheme();
    if (isset($d['id'])) {
        $ts->setId($d['id']);
    }
    if (isset($d['name'])) {
        $ts->setName($d['name']);
    }
    if (isset($d['tax_type_code'])) {
        $ts->setTaxTypeCode($d['tax_type_code']);
    }
    if (isset($d['currency_code'])) {
        $ts->setCurrencyCode($d['currency_code']);
    }
    return $ts;
}

/** @param array<string, mixed> $d */
function buildTaxCategory(array $d): TaxCategory
{
    $tc = new TaxCategory();
    if (array_key_exists('id', $d) || array_key_exists('id_attributes', $d)) {
        $tc->setId($d['id'] ?? null, array_key_exists('id_attributes', $d) ? $d['id_attributes'] : null);
    }
    if (isset($d['name'])) {
        $tc->setName($d['name']);
    }
    if (array_key_exists('percent', $d)) {
        $tc->setPercent($d['percent'] !== null ? (float) $d['percent'] : null);
    }
    if (isset($d['tax_scheme'])) {
        $tc->setTaxScheme(buildTaxScheme($d['tax_scheme']));
    }
    if (isset($d['tax_exemption_reason'])) {
        $tc->setTaxExemptionReason($d['tax_exemption_reason']);
    }
    if (isset($d['tax_exemption_reason_code'])) {
        $tc->setTaxExemptionReasonCode($d['tax_exemption_reason_code']);
    }
    return $tc;
}

/** @param array<string, mixed> $d */
function buildClassifiedTaxCategory(array $d): ClassifiedTaxCategory
{
    $tc = new ClassifiedTaxCategory();
    if (isset($d['id'])) {
        $tc->setId($d['id']);
    }
    if (isset($d['name'])) {
        $tc->setName($d['name']);
    }
    if (array_key_exists('percent', $d)) {
        $tc->setPercent($d['percent'] !== null ? (float) $d['percent'] : null);
    }
    if (isset($d['scheme_id'])) {
        $tc->setSchemeId($d['scheme_id']);
    }
    if (isset($d['scheme_name'])) {
        $tc->setSchemeName($d['scheme_name']);
    }
    if (isset($d['tax_scheme'])) {
        $tc->setTaxScheme(buildTaxScheme($d['tax_scheme']));
    }
    if (isset($d['tax_exemption_reason'])) {
        $tc->setTaxExemptionReason($d['tax_exemption_reason']);
    }
    if (isset($d['tax_exemption_reason_code'])) {
        $tc->setTaxExemptionReasonCode($d['tax_exemption_reason_code']);
    }
    return $tc;
}

/** @param array<string, mixed> $d */
function buildParty(array $d): Party
{
    $p = new Party();
    if (isset($d['endpoint_id']) || isset($d['endpoint_id_scheme_id'])) {
        $p->setEndpointId($d['endpoint_id'] ?? null, $d['endpoint_id_scheme_id'] ?? null);
    }
    if (isset($d['party_identification_id'])) {
        $p->setPartyIdentificationId($d['party_identification_id']);
    }
    if (isset($d['party_identification_scheme_id'])) {
        $p->setPartyIdentificationSchemeId($d['party_identification_scheme_id']);
    }
    if (isset($d['party_identification_scheme_name'])) {
        $p->setPartyIdentificationSchemeName($d['party_identification_scheme_name']);
    }
    if (isset($d['name'])) {
        $p->setName($d['name']);
    }
    if (isset($d['postal_address'])) {
        $p->setPostalAddress(buildAddress($d['postal_address']));
    }
    if (isset($d['physical_location'])) {
        $p->setPhysicalLocation(buildAddress($d['physical_location']));
    }
    if (isset($d['party_tax_scheme'])) {
        $pts = new PartyTaxScheme();
        if (isset($d['party_tax_scheme']['registration_name'])) {
            $pts->setRegistrationName($d['party_tax_scheme']['registration_name']);
        }
        if (isset($d['party_tax_scheme']['company_id'])) {
            $pts->setCompanyId($d['party_tax_scheme']['company_id']);
        }
        if (isset($d['party_tax_scheme']['tax_scheme'])) {
            $pts->setTaxScheme(buildTaxScheme($d['party_tax_scheme']['tax_scheme']));
        }
        $p->setPartyTaxScheme($pts);
    }
    if (isset($d['legal_entity'])) {
        $le = new LegalEntity();
        if (isset($d['legal_entity']['registration_name'])) {
            $le->setRegistrationName($d['legal_entity']['registration_name']);
        }
        if (isset($d['legal_entity']['company_id'])) {
            $le->setCompanyId(
                $d['legal_entity']['company_id'],
                $d['legal_entity']['company_id_attributes'] ?? null
            );
        }
        if (isset($d['legal_entity']['company_legal_form'])) {
            $le->setCompanyLegalForm(
                $d['legal_entity']['company_legal_form'],
                $d['legal_entity']['company_legal_form_attributes'] ?? null
            );
        }
        $p->setLegalEntity($le);
    }
    if (isset($d['contact'])) {
        $p->setContact(buildContact($d['contact']));
    }
    return $p;
}

/** @param array<string, mixed> $d */
function buildAccountingParty(array $d): AccountingParty
{
    $ap = new AccountingParty();
    if (isset($d['supplier_assigned_account_id'])) {
        $ap->setSupplierAssignedAccountId($d['supplier_assigned_account_id']);
    }
    if (isset($d['party'])) {
        $ap->setParty(buildParty($d['party']));
    }
    if (isset($d['accounting_contact'])) {
        $ap->setAccountingContact(buildContact($d['accounting_contact']));
    }
    return $ap;
}

/** @param array<string, mixed> $d */
function buildAllowanceCharge(array $d): AllowanceCharge
{
    $ac = new AllowanceCharge();
    $ac->setChargeIndicator((bool) ($d['charge_indicator'] ?? false));
    if (array_key_exists('allowance_charge_reason_code', $d)) {
        $ac->setAllowanceChargeReasonCode($d['allowance_charge_reason_code']);
    }
    if (isset($d['allowance_charge_reason'])) {
        $ac->setAllowanceChargeReason($d['allowance_charge_reason']);
    }
    if (array_key_exists('multiplier_factor_numeric', $d)) {
        $ac->setMultiplierFactorNumeric((float) $d['multiplier_factor_numeric']);
    }
    if (array_key_exists('base_amount', $d)) {
        $ac->setBaseAmount((float) $d['base_amount']);
    }
    if (array_key_exists('amount', $d)) {
        $ac->setAmount((float) $d['amount']);
    }
    if (isset($d['tax_category'])) {
        $ac->setTaxCategory(buildTaxCategory($d['tax_category']));
    }
    return $ac;
}

/** @param array<string, mixed> $d */
function buildTaxTotal(array $d): TaxTotal
{
    $tt = new TaxTotal();
    if (array_key_exists('tax_amount', $d)) {
        $tt->setTaxAmount((float) $d['tax_amount']);
    }
    if (isset($d['tax_sub_totals'])) {
        foreach ($d['tax_sub_totals'] as $st) {
            $sub = new TaxSubTotal();
            if (array_key_exists('taxable_amount', $st)) {
                $sub->setTaxableAmount((float) $st['taxable_amount']);
            }
            if (array_key_exists('tax_amount', $st)) {
                $sub->setTaxAmount((float) $st['tax_amount']);
            }
            if (array_key_exists('percent', $st)) {
                $sub->setPercent((float) $st['percent']);
            }
            if (isset($st['tax_category'])) {
                $sub->setTaxCategory(buildTaxCategory($st['tax_category']));
            }
            $tt->addTaxSubTotal($sub);
        }
    }
    return $tt;
}

/** @param array<string, mixed> $d */
function buildLine(array $d, string $kind): InvoiceLine
{
    $line = match ($kind) {
        'credit_note' => new CreditNoteLine(),
        'debit_note' => new DebitNoteLine(),
        default => new InvoiceLine(),
    };
    if (isset($d['id'])) {
        $line->setId((string) $d['id']);
    }
    if (isset($d['note'])) {
        $line->setNote($d['note']);
    }
    if (array_key_exists('invoiced_quantity', $d)) {
        $line->setInvoicedQuantity((float) $d['invoiced_quantity']);
    }
    if (array_key_exists('credited_quantity', $d) && $line instanceof CreditNoteLine) {
        $line->setCreditedQuantity((float) $d['credited_quantity']);
    }
    if (array_key_exists('debited_quantity', $d) && $line instanceof DebitNoteLine) {
        $line->setDebitedQuantity((float) $d['debited_quantity']);
    }
    if (array_key_exists('unit_code', $d)) {
        $line->setUnitCode($d['unit_code']);
    }
    if (array_key_exists('unit_code_list_id', $d)) {
        $line->setUnitCodeListId($d['unit_code_list_id']);
    }
    if (array_key_exists('line_extension_amount', $d)) {
        $line->setLineExtensionAmount((float) $d['line_extension_amount']);
    }
    if (isset($d['accounting_cost_code'])) {
        $line->setAccountingCostCode($d['accounting_cost_code']);
    }
    if (isset($d['accounting_cost'])) {
        $line->setAccountingCost($d['accounting_cost']);
    }
    if (isset($d['invoice_period'])) {
        $ip = new InvoicePeriod();
        if (isset($d['invoice_period']['start_date'])) {
            $ip->setStartDate(parseDate($d['invoice_period']['start_date']));
        }
        if (isset($d['invoice_period']['end_date'])) {
            $ip->setEndDate(parseDate($d['invoice_period']['end_date']));
        }
        if (isset($d['invoice_period']['description_code'])) {
            $ip->setDescriptionCode((int) $d['invoice_period']['description_code']);
        }
        $line->setInvoicePeriod($ip);
    }
    if (isset($d['order_line_reference'])) {
        $olr = new OrderLineReference();
        if (isset($d['order_line_reference']['line_id'])) {
            $olr->setLineId($d['order_line_reference']['line_id']);
        }
        $line->setOrderLineReference($olr);
    }
    if (isset($d['allowance_charges'])) {
        $acs = [];
        foreach ($d['allowance_charges'] as $ac) {
            $acs[] = buildAllowanceCharge($ac);
        }
        $line->setAllowanceCharges($acs);
    }
    if (isset($d['tax_total'])) {
        $line->setTaxTotal(buildTaxTotal($d['tax_total']));
    }
    if (isset($d['item'])) {
        $it = $d['item'];
        $item = new Item();
        if (isset($it['description'])) {
            $item->setDescription($it['description']);
        }
        if (isset($it['name'])) {
            $item->setName($it['name']);
        }
        if (isset($it['buyers_item_identification'])) {
            $item->setBuyersItemIdentification($it['buyers_item_identification']);
        }
        if (isset($it['sellers_item_identification'])) {
            $item->setSellersItemIdentification($it['sellers_item_identification']);
        }
        if (isset($it['standard_item_identification'])) {
            $item->setStandardItemIdentification(
                $it['standard_item_identification'],
                $it['standard_item_identification_attributes'] ?? null
            );
        }
        if (isset($it['origin_country'])) {
            $item->setOriginCountry(buildCountry($it['origin_country']));
        }
        if (isset($it['commodity_classification'])) {
            $cc = new CommodityClassification();
            if (isset($it['commodity_classification']['item_classification_code'])) {
                $cc->setItemClassificationCode($it['commodity_classification']['item_classification_code']);
            }
            if (isset($it['commodity_classification']['item_classification_list_id'])) {
                $cc->setItemClassificationListId($it['commodity_classification']['item_classification_list_id']);
            }
            if (isset($it['commodity_classification']['item_classification_list_version_id'])) {
                $cc->setItemClassificationListVersionId($it['commodity_classification']['item_classification_list_version_id']);
            }
            $item->setCommodityClassification($cc);
        }
        if (isset($it['classified_tax_category'])) {
            $item->setClassifiedTaxCategory(buildClassifiedTaxCategory($it['classified_tax_category']));
        }
        if (isset($it['additional_item_properties'])) {
            $props = [];
            foreach ($it['additional_item_properties'] as $pr) {
                $p = new AdditionalItemProperty();
                if (isset($pr['name'])) {
                    $p->setName($pr['name']);
                }
                if (isset($pr['value'])) {
                    $p->setValue($pr['value']);
                }
                $props[] = $p;
            }
            $item->setAdditionalItemProperties($props);
        }
        $line->setItem($item);
    }
    if (isset($d['price'])) {
        $pr = $d['price'];
        $price = new Price();
        if (array_key_exists('price_amount', $pr)) {
            $price->setPriceAmount((float) $pr['price_amount']);
        }
        if (array_key_exists('base_quantity', $pr)) {
            $price->setBaseQuantity((float) $pr['base_quantity']);
        }
        if (array_key_exists('unit_code', $pr)) {
            $price->setUnitCode($pr['unit_code']);
        }
        if (array_key_exists('unit_code_list_id', $pr)) {
            $price->setUnitCodeListId($pr['unit_code_list_id']);
        }
        if (isset($pr['allowance_charge'])) {
            $price->setAllowanceCharge(buildAllowanceCharge($pr['allowance_charge']));
        }
        $line->setPrice($price);
    }
    return $line;
}

/** @param array<string, mixed> $d */
function buildDocument(array $d, string $kind, string $assetsDir): Invoice
{
    $doc = match ($kind) {
        'credit_note' => new CreditNote(),
        'debit_note' => new DebitNote(),
        default => new Invoice(),
    };

    if (array_key_exists('ubl_version_id', $d)) {
        $doc->setUBLVersionId($d['ubl_version_id']);
    }
    if (array_key_exists('customization_id', $d)) {
        $doc->setCustomizationId($d['customization_id']);
    }
    if (array_key_exists('profile_id', $d)) {
        $doc->setProfileId($d['profile_id']);
    }
    if (array_key_exists('id', $d)) {
        $doc->setId($d['id']);
    }
    if (array_key_exists('copy_indicator', $d)) {
        $doc->setCopyIndicator((bool) $d['copy_indicator']);
    }
    if (isset($d['issue_date'])) {
        $doc->setIssueDate(parseDate($d['issue_date']));
    }
    if (isset($d['issue_time'])) {
        $doc->setIssueTime(parseTime($d['issue_time']));
    }
    if (isset($d['due_date'])) {
        $doc->setDueDate(parseDate($d['due_date']));
    }
    if (array_key_exists('invoice_type_code', $d)) {
        $doc->setInvoiceTypeCode($d['invoice_type_code'] !== null ? (int) $d['invoice_type_code'] : null);
    }
    if (isset($d['note'])) {
        $doc->setNote($d['note']);
    }
    if (isset($d['tax_point_date'])) {
        $doc->setTaxPointDate(parseDate($d['tax_point_date']));
    }
    if (array_key_exists('document_currency_code', $d)) {
        $doc->setDocumentCurrencyCode($d['document_currency_code']);
    }
    if (array_key_exists('tax_currency_code', $d)) {
        $doc->setTaxCurrencyCode($d['tax_currency_code']);
    }
    if (isset($d['accounting_cost_code'])) {
        $doc->setAccountingCostCode($d['accounting_cost_code']);
    }
    if (isset($d['buyer_reference'])) {
        $doc->setBuyerReference($d['buyer_reference']);
    }
    if (isset($d['invoice_period'])) {
        $ip = new InvoicePeriod();
        if (isset($d['invoice_period']['start_date'])) {
            $ip->setStartDate(parseDate($d['invoice_period']['start_date']));
        }
        if (isset($d['invoice_period']['end_date'])) {
            $ip->setEndDate(parseDate($d['invoice_period']['end_date']));
        }
        if (isset($d['invoice_period']['description_code'])) {
            $ip->setDescriptionCode((int) $d['invoice_period']['description_code']);
        }
        $doc->setInvoicePeriod($ip);
    }
    if (isset($d['order_reference'])) {
        $or = new OrderReference();
        if (isset($d['order_reference']['id'])) {
            $or->setId($d['order_reference']['id']);
        }
        if (isset($d['order_reference']['sales_order_id'])) {
            $or->setSalesOrderId($d['order_reference']['sales_order_id']);
        }
        if (isset($d['order_reference']['issue_date'])) {
            $or->setIssueDate(parseDate($d['order_reference']['issue_date']));
        }
        $doc->setOrderReference($or);
    }
    if (isset($d['billing_reference'])) {
        $br = new BillingReference();
        if (isset($d['billing_reference']['invoice_document_reference'])) {
            $idr = new InvoiceDocumentReference();
            $src = $d['billing_reference']['invoice_document_reference'];
            if (isset($src['original_invoice_id'])) {
                $idr->setOriginalInvoiceId($src['original_invoice_id']);
            }
            if (isset($src['issue_date'])) {
                $idr->setIssueDate(parseDate($src['issue_date']));
            }
            $br->setInvoiceDocumentReference($idr);
        }
        $doc->setBillingReference($br);
    }
    if (isset($d['contract_document_reference'])) {
        $doc->setContractDocumentReference((new ContractDocumentReference())->setId($d['contract_document_reference']['id'] ?? null));
    }
    if (isset($d['despatch_document_reference'])) {
        $doc->setDespatchDocumentReference((new DespatchDocumentReference())->setId($d['despatch_document_reference']['id'] ?? null));
    }
    if (isset($d['receipt_document_reference'])) {
        $doc->setReceiptDocumentReference((new ReceiptDocumentReference())->setId($d['receipt_document_reference']['id'] ?? null));
    }
    if (isset($d['originator_document_reference'])) {
        $doc->setOriginatorDocumentReference((new OriginatorDocumentReference())->setId($d['originator_document_reference']['id'] ?? null));
    }
    if (isset($d['project_reference'])) {
        $doc->setProjectReference((new ProjectReference())->setId($d['project_reference']['id'] ?? null));
    }
    if (isset($d['additional_document_references'])) {
        foreach ($d['additional_document_references'] as $ref) {
            $adr = new AdditionalDocumentReference();
            if (isset($ref['id'])) {
                $adr->setId($ref['id']);
            }
            if (isset($ref['document_type_code'])) {
                $adr->setDocumentTypeCode($ref['document_type_code']);
            }
            if (isset($ref['document_type'])) {
                $adr->setDocumentType($ref['document_type']);
            }
            if (isset($ref['document_description'])) {
                $adr->setDocumentDescription($ref['document_description']);
            }
            if (isset($ref['attachment'])) {
                $att = new Attachment();
                $as = $ref['attachment'];
                if (isset($as['synthetic_pdf_file'])) {
                    $att->setFilePath($assetsDir . '/' . $as['synthetic_pdf_file']);
                }
                if (isset($as['base64_content'])) {
                    $att->setBase64Content(
                        $as['base64_content'],
                        $as['file_name'] ?? null,
                        $as['mime_type'] ?? null
                    );
                }
                if (isset($as['external_reference'])) {
                    $att->setExternalReference($as['external_reference']);
                }
                $adr->setAttachment($att);
            }
            $doc->addAdditionalDocumentReference($adr);
        }
    }
    if (isset($d['accounting_supplier_party'])) {
        $doc->setAccountingSupplierParty(buildAccountingParty($d['accounting_supplier_party']));
    }
    if (isset($d['accounting_customer_party'])) {
        $doc->setAccountingCustomerParty(buildAccountingParty($d['accounting_customer_party']));
    }
    if (isset($d['payee_party'])) {
        $pp = new PayeeParty();
        $ps = $d['payee_party'];
        if (isset($ps['party_identification_id'])) {
            $pp->setPartyIdentificationId($ps['party_identification_id']);
        }
        if (isset($ps['party_identification_scheme_id'])) {
            $pp->setPartyIdentificationSchemeId($ps['party_identification_scheme_id']);
        }
        if (isset($ps['party_name'])) {
            $pp->setPartyName($ps['party_name']);
        }
        if (isset($ps['party_legal_entity_company_id'])) {
            $pp->setPartyLegalEntityCompanyId($ps['party_legal_entity_company_id']);
        }
        if (isset($ps['party_legal_entity_company_scheme_id'])) {
            $pp->setPartyLegalEntityCompanySchemeId($ps['party_legal_entity_company_scheme_id']);
        }
        $doc->setPayeeParty($pp);
    }
    if (isset($d['delivery'])) {
        $del = new Delivery();
        $ds = $d['delivery'];
        if (isset($ds['actual_delivery_date'])) {
            $del->setActualDeliveryDate(parseDate($ds['actual_delivery_date']));
        }
        if (isset($ds['delivery_location'])) {
            $del->setDeliveryLocation(buildAddress($ds['delivery_location']));
        }
        if (isset($ds['delivery_party'])) {
            $del->setDeliveryParty(buildParty($ds['delivery_party']));
        }
        $doc->setDelivery($del);
    }
    if (isset($d['payment_means'])) {
        $pms = [];
        foreach ($d['payment_means'] as $pmsrc) {
            $pm = new PaymentMeans();
            if (array_key_exists('payment_means_code', $pmsrc) || array_key_exists('payment_means_code_attributes', $pmsrc)) {
                $pm->setPaymentMeansCode(
                    $pmsrc['payment_means_code'] ?? null,
                    array_key_exists('payment_means_code_attributes', $pmsrc) ? $pmsrc['payment_means_code_attributes'] : null
                );
            }
            if (isset($pmsrc['payment_due_date'])) {
                $pm->setPaymentDueDate(parseDate($pmsrc['payment_due_date']));
            }
            if (isset($pmsrc['instruction_id'])) {
                $pm->setInstructionId($pmsrc['instruction_id']);
            }
            if (isset($pmsrc['instruction_note'])) {
                $pm->setInstructionNote($pmsrc['instruction_note']);
            }
            if (isset($pmsrc['payment_id'])) {
                $pm->setPaymentId($pmsrc['payment_id']);
            }
            if (isset($pmsrc['payee_financial_account'])) {
                $pfa = new PayeeFinancialAccount();
                $pfas = $pmsrc['payee_financial_account'];
                if (isset($pfas['id'])) {
                    $pfa->setId($pfas['id']);
                }
                if (isset($pfas['name'])) {
                    $pfa->setName($pfas['name']);
                }
                if (isset($pfas['financial_institution_branch'])) {
                    $fib = new FinancialInstitutionBranch();
                    if (isset($pfas['financial_institution_branch']['id'])) {
                        $fib->setId($pfas['financial_institution_branch']['id']);
                    }
                    $pfa->setFinancialInstitutionBranch($fib);
                }
                $pm->setPayeeFinancialAccount($pfa);
            }
            if (isset($pmsrc['payment_mandate'])) {
                $mandate = new PaymentMandate();
                $ms = $pmsrc['payment_mandate'];
                if (isset($ms['id'])) {
                    $mandate->setId($ms['id']);
                }
                if (isset($ms['payee_financial_account'])) {
                    $mpfa = new PayeeFinancialAccount();
                    if (isset($ms['payee_financial_account']['id'])) {
                        $mpfa->setId($ms['payee_financial_account']['id']);
                    }
                    $mandate->setPayeeFinancialAccount($mpfa);
                }
                $pm->setPaymentMandate($mandate);
            }
            $pms[] = $pm;
        }
        $doc->setPaymentMeans($pms);
    }
    if (isset($d['payment_terms'])) {
        $pt = new PaymentTerms();
        $pts = $d['payment_terms'];
        if (isset($pts['note'])) {
            $pt->setNote($pts['note']);
        }
        if (array_key_exists('settlement_discount_percent', $pts)) {
            $pt->setSettlementDiscountPercent((float) $pts['settlement_discount_percent']);
        }
        if (array_key_exists('amount', $pts)) {
            $pt->setAmount((float) $pts['amount']);
        }
        if (isset($pts['settlement_period'])) {
            $sp = new SettlementPeriod();
            if (isset($pts['settlement_period']['start_date'])) {
                $sp->setStartDate(parseDate($pts['settlement_period']['start_date']));
            }
            if (isset($pts['settlement_period']['end_date'])) {
                $sp->setEndDate(parseDate($pts['settlement_period']['end_date']));
            }
            $pt->setSettlementPeriod($sp);
        }
        $doc->setPaymentTerms($pt);
    }
    if (isset($d['allowance_charges'])) {
        $acs = [];
        foreach ($d['allowance_charges'] as $ac) {
            $acs[] = buildAllowanceCharge($ac);
        }
        $doc->setAllowanceCharges($acs);
    }
    if (isset($d['tax_total'])) {
        $doc->setTaxTotal(buildTaxTotal($d['tax_total']));
    }
    if (isset($d['legal_monetary_total'])) {
        $lmt = new LegalMonetaryTotal();
        $lmts = $d['legal_monetary_total'];
        if (array_key_exists('line_extension_amount', $lmts)) {
            $lmt->setLineExtensionAmount((float) $lmts['line_extension_amount']);
        }
        if (array_key_exists('tax_exclusive_amount', $lmts)) {
            $lmt->setTaxExclusiveAmount((float) $lmts['tax_exclusive_amount']);
        }
        if (array_key_exists('tax_inclusive_amount', $lmts)) {
            $lmt->setTaxInclusiveAmount((float) $lmts['tax_inclusive_amount']);
        }
        if (array_key_exists('allowance_total_amount', $lmts)) {
            $lmt->setAllowanceTotalAmount((float) $lmts['allowance_total_amount']);
        }
        if (array_key_exists('charge_total_amount', $lmts)) {
            $lmt->setChargeTotalAmount((float) $lmts['charge_total_amount']);
        }
        if (array_key_exists('prepaid_amount', $lmts)) {
            $lmt->setPrepaidAmount((float) $lmts['prepaid_amount']);
        }
        if (array_key_exists('payable_rounding_amount', $lmts)) {
            $lmt->setPayableRoundingAmount((float) $lmts['payable_rounding_amount']);
        }
        if (array_key_exists('payable_amount', $lmts)) {
            $lmt->setPayableAmount((float) $lmts['payable_amount']);
        }
        $doc->setLegalMonetaryTotal($lmt);
    }
    if ($doc instanceof CreditNote && isset($d['credit_note_lines'])) {
        $lines = [];
        foreach ($d['credit_note_lines'] as $l) {
            $lines[] = buildLine($l, 'credit_note');
        }
        $doc->setCreditNoteLines($lines);
    } elseif ($doc instanceof DebitNote && isset($d['debit_note_lines'])) {
        $lines = [];
        foreach ($d['debit_note_lines'] as $l) {
            $lines[] = buildLine($l, 'debit_note');
        }
        $doc->setDebitNoteLines($lines);
    } elseif (isset($d['invoice_lines'])) {
        $lines = [];
        foreach ($d['invoice_lines'] as $l) {
            $lines[] = buildLine($l, 'invoice');
        }
        $doc->setInvoiceLines($lines);
    }

    return $doc;
}

/** @return array<string, mixed>|null */
function dumpAddress(?Address $a): ?array
{
    if ($a === null) {
        return null;
    }
    return [
        'street_name' => $a->getStreetName(),
        'additional_street_name' => $a->getAdditionalStreetName(),
        'building_number' => $a->getBuildingNumber(),
        'city_name' => $a->getCityName(),
        'postal_zone' => $a->getPostalZone(),
        'country_subentity' => $a->getCountrySubentity(),
        'address_lines' => array_map(
            static fn (AddressLine $l): ?string => $l->getLine(),
            array_values($a->getAddressLines())
        ),
        'country' => $a->getCountry() !== null ? [
            'identification_code' => $a->getCountry()->getIdentificationCode(),
            'list_id' => $a->getCountry()->getListId(),
        ] : null,
    ];
}

/** @return array<string, mixed>|null */
function dumpContact(?Contact $c): ?array
{
    if ($c === null) {
        return null;
    }
    return [
        'id' => $c->getId(),
        'name' => $c->getName(),
        'telephone' => $c->getTelephone(),
        'telefax' => $c->getTelefax(),
        'electronic_mail' => $c->getElectronicMail(),
    ];
}

/** @return array<string, mixed>|null */
function dumpTaxScheme(?TaxScheme $ts): ?array
{
    if ($ts === null) {
        return null;
    }
    return [
        'id' => $ts->getId(),
        'name' => $ts->getName(),
        'tax_type_code' => $ts->getTaxTypeCode(),
        'currency_code' => $ts->getCurrencyCode(),
    ];
}

/** @return array<string, mixed>|null */
function dumpTaxCategory(?TaxCategory $tc): ?array
{
    if ($tc === null) {
        return null;
    }
    return [
        'id' => $tc->getId(),
        'name' => $tc->getName(),
        'percent' => $tc->getPercent(),
        'tax_exemption_reason' => $tc->getTaxExemptionReason(),
        'tax_exemption_reason_code' => $tc->getTaxExemptionReasonCode(),
        'tax_scheme' => dumpTaxScheme($tc->getTaxScheme()),
    ];
}

/** @return array<string, mixed>|null */
function dumpParty(?Party $p): ?array
{
    if ($p === null) {
        return null;
    }
    return [
        'endpoint_id' => $p->getEndpointId(),
        'endpoint_id_scheme_id' => $p->getEndpointIDSchemeId(),
        'party_identification_id' => $p->getPartyIdentificationId(),
        'party_identification_scheme_id' => $p->getPartyIdentificationSchemeId(),
        'party_identification_scheme_name' => $p->getPartyIdentificationSchemeName(),
        'name' => $p->getName(),
        'postal_address' => dumpAddress($p->getPostalAddress()),
        'physical_location' => dumpAddress($p->getPhysicalLocation()),
        'party_tax_scheme' => $p->getPartyTaxScheme() !== null ? [
            'registration_name' => $p->getPartyTaxScheme()->getRegistrationName(),
            'company_id' => $p->getPartyTaxScheme()->getCompanyId(),
            'tax_scheme' => dumpTaxScheme($p->getPartyTaxScheme()->getTaxScheme()),
        ] : null,
        'legal_entity' => $p->getLegalEntity() !== null ? [
            'registration_name' => $p->getLegalEntity()->getRegistrationName(),
            'company_id' => $p->getLegalEntity()->getCompanyId(),
            'company_id_attributes' => $p->getLegalEntity()->getCompanyIdAttributes(),
        ] : null,
        'contact' => dumpContact($p->getContact()),
    ];
}

/** @return array<string, mixed>|null */
function dumpAllowanceCharge(?AllowanceCharge $ac): ?array
{
    if ($ac === null) {
        return null;
    }
    return [
        'charge_indicator' => $ac->isChargeIndicator(),
        'allowance_charge_reason_code' => $ac->getAllowanceChargeReasonCode(),
        'allowance_charge_reason' => $ac->getAllowanceChargeReason(),
        'multiplier_factor_numeric' => $ac->getMultiplierFactorNumeric(),
        'base_amount' => $ac->getBaseAmount(),
        'amount' => $ac->getAmount(),
        'tax_category' => dumpTaxCategory($ac->getTaxCategory()),
    ];
}

/** @return array<string, mixed>|null */
function dumpTaxTotal(?TaxTotal $tt): ?array
{
    if ($tt === null) {
        return null;
    }
    return [
        'tax_amount' => $tt->getTaxAmount(),
        'tax_sub_totals' => array_map(
            static fn (TaxSubTotal $st): array => [
                'taxable_amount' => $st->getTaxableAmount(),
                'tax_amount' => $st->getTaxAmount(),
                'percent' => $st->getPercent(),
                'tax_category' => dumpTaxCategory($st->getTaxCategory()),
            ],
            array_values($tt->getTaxSubTotals())
        ),
    ];
}

/** @return array<string, mixed> */
function dumpDocument(Invoice $doc): array
{
    $kind = match (true) {
        $doc instanceof CreditNote => 'CreditNote',
        $doc instanceof DebitNote => 'DebitNote',
        default => 'Invoice',
    };

    $lines = $doc instanceof CreditNote
        ? ($doc->getCreditNoteLines() ?? [])
        : ($doc instanceof DebitNote ? ($doc->getDebitNoteLines() ?? []) : ($doc->getInvoiceLines() ?? []));

    return [
        'kind' => $kind,
        'ubl_version_id' => $doc->getUBLVersionId(),
        'customization_id' => $doc->getCustomizationId(),
        'profile_id' => $doc->getProfileId(),
        'id' => $doc->getId(),
        'copy_indicator' => $doc->isCopyIndicator(),
        'issue_date' => $doc->getIssueDate()?->format('Y-m-d'),
        'issue_time' => $doc->getIssueTime()?->format('H:i:s'),
        'due_date' => $doc->getDueDate()?->format('Y-m-d'),
        'invoice_type_code' => $doc->getInvoiceTypeCode(),
        'note' => $doc->getNote(),
        'tax_point_date' => $doc->getTaxPointDate()?->format('Y-m-d'),
        'document_currency_code' => $doc->getDocumentCurrencyCode(),
        'tax_currency_code' => $doc->getTaxCurrencyCode(),
        'accounting_cost_code' => $doc->getAccountingCostCode(),
        'buyer_reference' => $doc->getBuyerReference(),
        'invoice_period' => $doc->getInvoicePeriod() !== null ? [
            'start_date' => $doc->getInvoicePeriod()->getStartDate()?->format('Y-m-d'),
            'end_date' => $doc->getInvoicePeriod()->getEndDate()?->format('Y-m-d'),
            'description_code' => $doc->getInvoicePeriod()->getDescriptionCode(),
        ] : null,
        'order_reference' => $doc->getOrderReference() !== null ? [
            'id' => $doc->getOrderReference()->getId(),
            'sales_order_id' => $doc->getOrderReference()->getSalesOrderId(),
            'issue_date' => $doc->getOrderReference()->getIssueDate()?->format('Y-m-d'),
        ] : null,
        'billing_reference' => $doc->getBillingReference() !== null ? [
            'invoice_document_reference' => $doc->getBillingReference()->getInvoiceDocumentReference() !== null ? [
                'original_invoice_id' => $doc->getBillingReference()->getInvoiceDocumentReference()->getOriginalInvoiceId(),
                'issue_date' => $doc->getBillingReference()->getInvoiceDocumentReference()->getIssueDate()?->format('Y-m-d'),
            ] : null,
        ] : null,
        'contract_document_reference' => $doc->getContractDocumentReference()?->getId(),
        'despatch_document_reference' => $doc->getDespatchDocumentReference()?->getId(),
        'receipt_document_reference' => $doc->getReceiptDocumentReference()?->getId(),
        'originator_document_reference' => $doc->getOriginatorDocumentReference()?->getId(),
        'project_reference' => $doc->getProjectReference()?->getId(),
        'additional_document_references' => array_map(
            static fn (AdditionalDocumentReference $adr): array => [
                'id' => $adr->getId(),
                'document_type_code' => $adr->getDocumentTypeCode(),
                'document_type' => $adr->getDocumentType(),
                'document_description' => $adr->getDocumentDescription(),
                'attachment' => $adr->getAttachment() !== null ? [
                    'base64_content' => $adr->getAttachment()->getBase64Content(),
                    'file_name' => $adr->getAttachment()->getFileName(),
                    'mime_type' => $adr->getAttachment()->getMimeType(),
                    'external_reference' => $adr->getAttachment()->getExternalReference(),
                ] : null,
            ],
            array_values($doc->getAdditionalDocumentReferences())
        ),
        'accounting_supplier_party' => $doc->getAccountingSupplierParty() !== null ? [
            'supplier_assigned_account_id' => $doc->getAccountingSupplierParty()->getSupplierAssignedAccountId(),
            'party' => dumpParty($doc->getAccountingSupplierParty()->getParty()),
            'accounting_contact' => dumpContact($doc->getAccountingSupplierParty()->getAccountingContact()),
        ] : null,
        'accounting_customer_party' => $doc->getAccountingCustomerParty() !== null ? [
            'supplier_assigned_account_id' => $doc->getAccountingCustomerParty()->getSupplierAssignedAccountId(),
            'party' => dumpParty($doc->getAccountingCustomerParty()->getParty()),
            'accounting_contact' => dumpContact($doc->getAccountingCustomerParty()->getAccountingContact()),
        ] : null,
        'payee_party' => $doc->getPayeeParty() !== null ? [
            'party_identification_id' => $doc->getPayeeParty()->getPartyIdentificationId(),
            'party_identification_scheme_id' => $doc->getPayeeParty()->getPartyIdentificationSchemeId(),
            'party_name' => $doc->getPayeeParty()->getPartyName(),
            'party_legal_entity_company_id' => $doc->getPayeeParty()->getPartyLegalEntityCompanyId(),
            'party_legal_entity_company_scheme_id' => $doc->getPayeeParty()->getPartyLegalEntityCompanySchemeId(),
        ] : null,
        'delivery' => $doc->getDelivery() !== null ? [
            'actual_delivery_date' => $doc->getDelivery()->getActualDeliveryDate()?->format('Y-m-d'),
            'delivery_location_is_address' => $doc->getDelivery()->getDeliveryLocation() instanceof Address,
            'delivery_party_is_party' => $doc->getDelivery()->getDeliveryParty() instanceof Party,
        ] : null,
        'payment_means' => array_map(
            static fn (PaymentMeans $pm): array => [
                'payment_means_code' => $pm->getPaymentMeansCode(),
                'payment_due_date' => $pm->getPaymentDueDate()?->format('Y-m-d'),
                'instruction_id' => $pm->getInstructionId(),
                'instruction_note' => $pm->getInstructionNote(),
                'payment_id' => $pm->getPaymentId(),
                'payee_financial_account' => $pm->getPayeeFinancialAccount() !== null ? [
                    'id' => $pm->getPayeeFinancialAccount()->getId(),
                    'name' => $pm->getPayeeFinancialAccount()->getName(),
                    'financial_institution_branch_id' => $pm->getPayeeFinancialAccount()->getFinancialInstitutionBranch()?->getId(),
                ] : null,
                'payment_mandate' => $pm->getPaymentMandate() !== null ? [
                    'id' => $pm->getPaymentMandate()->getId(),
                    'payee_financial_account_id' => $pm->getPaymentMandate()->getPayeeFinancialAccount()?->getId(),
                ] : null,
            ],
            array_values($doc->getPaymentMeans() ?? [])
        ),
        'payment_terms' => $doc->getPaymentTerms() !== null ? [
            'note' => $doc->getPaymentTerms()->getNote(),
            'settlement_discount_percent' => $doc->getPaymentTerms()->getSettlementDiscountPercent(),
            'amount' => $doc->getPaymentTerms()->getAmount(),
            'settlement_period' => $doc->getPaymentTerms()->getSettlementPeriod() !== null ? [
                'start_date' => $doc->getPaymentTerms()->getSettlementPeriod()->getStartDate()?->format('Y-m-d'),
                'end_date' => $doc->getPaymentTerms()->getSettlementPeriod()->getEndDate()?->format('Y-m-d'),
            ] : null,
        ] : null,
        'allowance_charges' => array_map(
            static fn (AllowanceCharge $ac): array => dumpAllowanceCharge($ac),
            array_values($doc->getAllowanceCharges() ?? [])
        ),
        'tax_total' => dumpTaxTotal($doc->getTaxTotal()),
        'legal_monetary_total' => $doc->getLegalMonetaryTotal() !== null ? [
            'line_extension_amount' => $doc->getLegalMonetaryTotal()->getLineExtensionAmount(),
            'tax_exclusive_amount' => $doc->getLegalMonetaryTotal()->getTaxExclusiveAmount(),
            'tax_inclusive_amount' => $doc->getLegalMonetaryTotal()->getTaxInclusiveAmount(),
            'allowance_total_amount' => $doc->getLegalMonetaryTotal()->getAllowanceTotalAmount(),
            'charge_total_amount' => $doc->getLegalMonetaryTotal()->getChargeTotalAmount(),
            'prepaid_amount' => $doc->getLegalMonetaryTotal()->getPrepaidAmount(),
            'payable_rounding_amount' => $doc->getLegalMonetaryTotal()->getPayableRoundingAmount(),
            'payable_amount' => $doc->getLegalMonetaryTotal()->getPayableAmount(),
        ] : null,
        'lines' => array_map(
            static function (InvoiceLine $l): array {
                $item = $l->getItem();
                $price = $l->getPrice();
                return [
                    'id' => $l->getId(),
                    'note' => $l->getNote(),
                    'quantity' => $l->getInvoicedQuantity(),
                    'unit_code' => $l->getUnitCode(),
                    'unit_code_list_id' => $l->getUnitCodeListId(),
                    'line_extension_amount' => $l->getLineExtensionAmount(),
                    'accounting_cost_code' => $l->getAccountingCostCode(),
                    'accounting_cost' => $l->getAccountingCost(),
                    'invoice_period' => $l->getInvoicePeriod() !== null ? [
                        'start_date' => $l->getInvoicePeriod()->getStartDate()?->format('Y-m-d'),
                        'end_date' => $l->getInvoicePeriod()->getEndDate()?->format('Y-m-d'),
                        'description_code' => $l->getInvoicePeriod()->getDescriptionCode(),
                    ] : null,
                    'order_line_reference' => $l->getOrderLineReference()?->getLineId(),
                    'allowance_charges' => array_map(
                        static fn (AllowanceCharge $ac): array => dumpAllowanceCharge($ac),
                        array_values($l->getAllowanceCharges() ?? [])
                    ),
                    'tax_total' => dumpTaxTotal($l->getTaxTotal()),
                    'item' => $item !== null ? [
                        'description' => $item->getDescription(),
                        'name' => $item->getName(),
                        'buyers_item_identification' => $item->getBuyersItemIdentification(),
                        'sellers_item_identification' => $item->getSellersItemIdentification(),
                        'standard_item_identification' => $item->getStandardItemIdentification(),
                        'origin_country' => $item->getOriginCountry()?->getIdentificationCode(),
                        'commodity_classification' => $item->getCommodityClassification() !== null ? [
                            'item_classification_code' => $item->getCommodityClassification()->getItemClassificationCode(),
                            'item_classification_list_id' => $item->getCommodityClassification()->getItemClassificationListId(),
                            'item_classification_list_version_id' => $item->getCommodityClassification()->getItemClassificationListVersionId(),
                        ] : null,
                        'classified_tax_category' => $item->getClassifiedTaxCategory() !== null ? [
                            'id' => $item->getClassifiedTaxCategory()->getId(),
                            'name' => $item->getClassifiedTaxCategory()->getName(),
                            'percent' => $item->getClassifiedTaxCategory()->getPercent(),
                            'scheme_id' => $item->getClassifiedTaxCategory()->getSchemeId(),
                            'scheme_name' => $item->getClassifiedTaxCategory()->getSchemeName(),
                            'tax_exemption_reason' => $item->getClassifiedTaxCategory()->getTaxExemptionReason(),
                            'tax_exemption_reason_code' => $item->getClassifiedTaxCategory()->getTaxExemptionReasonCode(),
                            'tax_scheme' => dumpTaxScheme($item->getClassifiedTaxCategory()->getTaxScheme()),
                        ] : null,
                        'additional_item_properties_count' => count($item->getAdditionalItemProperties() ?? []),
                    ] : null,
                    'price' => $price !== null ? [
                        'price_amount' => $price->getPriceAmount(),
                        'base_quantity' => $price->getBaseQuantity(),
                        'unit_code' => $price->getUnitCode(),
                        'unit_code_list_id' => $price->getUnitCodeListId(),
                        'allowance_charge' => dumpAllowanceCharge($price->getAllowanceCharge()),
                    ] : null,
                ];
            },
            array_values($lines)
        ),
    ];
}

/**
 * Reference model of the exact decimal that the ports have and this PHP package has no type for.
 *
 * The cases of `decimal.json` go through these functions, and the Rust and Go ports are compared
 * with the result: one table, three implementations. A decimal is its sign and its digits before
 * and after the point, in the canonical form the ports keep.
 *
 * @return array{neg: bool, int: string, frac: string}|null
 */
function modelDecimalParse(string $text): ?array
{
    $text = (string) preg_replace('/^[ \t\n\r]+|[ \t\n\r]+$/', '', $text);
    $negative = false;
    if ($text !== '' && ($text[0] === '+' || $text[0] === '-')) {
        $negative = $text[0] === '-';
        $text = substr($text, 1);
    }
    $point = strpos($text, '.');
    $int = $point === false ? $text : substr($text, 0, $point);
    $frac = $point === false ? '' : substr($text, $point + 1);
    if (($int === '' && $frac === '') || !preg_match('/^[0-9]*$/', $int) || !preg_match('/^[0-9]*$/', $frac)) {
        return null;
    }
    $int = ltrim($int, '0');
    $frac = rtrim($frac, '0');

    return [
        'neg' => $negative && $int . $frac !== '',
        'int' => $int === '' ? '0' : $int,
        'frac' => $frac,
    ];
}

function modelDecimalString(array $decimal): string
{
    return ($decimal['neg'] ? '-' : '') . $decimal['int'] . ($decimal['frac'] === '' ? '' : '.' . $decimal['frac']);
}

/** Adds one to a number written as digits. */
function modelIncrement(string $digits): string
{
    for ($i = strlen($digits) - 1; $i >= 0; $i--) {
        if ($digits[$i] !== '9') {
            $digits[$i] = chr(ord($digits[$i]) + 1);
            return $digits;
        }
        $digits[$i] = '0';
    }

    return '1' . $digits;
}

function modelGrouped(string $integer, string $thousandsSeparator): string
{
    $groups = [];
    for ($end = strlen($integer); $end > 0; $end -= 3) {
        array_unshift($groups, substr($integer, max(0, $end - 3), min(3, $end)));
    }

    return implode($thousandsSeparator, $groups);
}

function modelDecimalFormat(array $decimal, ?int $decimals, string $decimalSeparator, string $thousandsSeparator): string
{
    if ($decimals === null || $decimals === 0) {
        $decimals = strlen($decimal['frac']);
    }
    if ($decimals < 0) {
        // A multiple of a power of ten, without a fraction.
        $places = -$decimals;
        $digits = str_pad($decimal['int'], $places + 1, '0', STR_PAD_LEFT);
        $cut = strlen($digits) - $places;
        $next = substr($digits, $cut, 1);
        if ($next === '' && $decimal['frac'] !== '') {
            $next = $decimal['frac'][0];
        }
        $kept = substr($digits, 0, $cut);
        if ($next !== '' && $next >= '5') {
            $kept = modelIncrement($kept);
        }
        $kept = ltrim($kept, '0');
        $negative = $decimal['neg'] && $kept !== '';

        return ($negative ? '-' : '') . modelGrouped($kept === '' ? '0' : $kept . str_repeat('0', $places), $thousandsSeparator);
    }
    if ($decimals === 0) {
        return ($decimal['neg'] ? '-' : '') . modelGrouped($decimal['int'], $thousandsSeparator);
    }
    $frac = $decimal['frac'];
    if (strlen($frac) > $decimals) {
        $kept = substr($frac, 0, $decimals);
        $roundUp = $frac[$decimals] >= '5';
    } else {
        $kept = str_pad($frac, $decimals, '0');
        $roundUp = false;
    }
    $all = $decimal['int'] . $kept;
    if ($roundUp) {
        $all = modelIncrement($all);
    }
    $integer = substr($all, 0, -$decimals);
    $fraction = substr($all, -$decimals);
    $negative = $decimal['neg'] && trim($all, '0') !== '';

    return ($negative ? '-' : '') . modelGrouped($integer, $thousandsSeparator) . $decimalSeparator . $fraction;
}

function modelDecimalCompare(array $a, array $b): int
{
    $aZero = $a['int'] === '0' && $a['frac'] === '';
    $bZero = $b['int'] === '0' && $b['frac'] === '';
    if ($aZero && $bZero) {
        return 0;
    }
    if ($aZero) {
        return $b['neg'] ? 1 : -1;
    }
    if ($bZero) {
        return $a['neg'] ? -1 : 1;
    }
    if ($a['neg'] !== $b['neg']) {
        return $a['neg'] ? -1 : 1;
    }
    $length = max(strlen($a['frac']), strlen($b['frac']));
    $magnitude = strlen($a['int']) <=> strlen($b['int'])
        ?: strcmp($a['int'], $b['int'])
        ?: strcmp(str_pad($a['frac'], $length, '0'), str_pad($b['frac'], $length, '0'));

    return $a['neg'] ? -$magnitude : $magnitude;
}

/**
 * The shortest decimal that reads back as the same float, written with plain digits: what the
 * ports take from a float.
 *
 * @return array{neg: bool, int: string, frac: string}|null
 */
function modelDecimalFromFloat(float $number): ?array
{
    if (!is_finite($number)) {
        return null;
    }
    $precision = ini_set('serialize_precision', '-1');
    $text = (string) json_encode($number);
    ini_set('serialize_precision', (string) $precision);
    if (!preg_match('/^(-?)([0-9]+)(?:\.([0-9]+))?(?:[eE]([+-]?[0-9]+))?$/', $text, $parts)) {
        return null;
    }
    $digits = $parts[2] . ($parts[3] ?? '');
    $point = strlen($parts[2]) + (int) ($parts[4] ?? 0);
    $leadingZeros = strlen($digits) - strlen(ltrim($digits, '0'));
    $digits = ltrim($digits, '0');
    $point -= $leadingZeros;
    if ($point <= 0) {
        $plain = '0.' . str_repeat('0', -$point) . $digits;
    } elseif ($point >= strlen($digits)) {
        $plain = $digits . str_repeat('0', $point - strlen($digits));
    } else {
        $plain = substr($digits, 0, $point) . '.' . substr($digits, $point);
    }

    return modelDecimalParse($parts[1] . $plain);
}

/**
 * @param array<string, mixed> $case
 * @param array<string, string> $generatedWriteXml
 * @return array<string, mixed>
 */
function dispatchCase(array $case, string $assetsDir, array $generatedWriteXml): array
{
    $op = (string) $case['op'];
    $input = is_array($case['input'] ?? null) ? $case['input'] : [];

    try {
        return match ($op) {
            'codelist.constants' => (function () use ($input): array {
                $map = [
                    'Schema' => Schema::class,
                    'InvoiceTypeCode' => InvoiceTypeCode::class,
                    'UNCL5305' => UNCL5305::class,
                    'UNCL4461' => UNCL4461::class,
                    'UnitCode' => UnitCode::class,
                    'EASCode' => EASCode::class,
                    'ICDCode' => ICDCode::class,
                    'VatExemptionCode' => VatExemptionCode::class,
                ];
                $cls = $map[(string) $input['class']];
                $constants = (new ReflectionClass($cls))->getConstants();
                ksort($constants);
                return ['status' => 'ok', 'constants' => $constants];
            })(),

            'decimal.parse' => (function () use ($input): array {
                $decimal = modelDecimalParse((string) $input['text']);
                return $decimal === null ? ['status' => 'error'] : ['status' => 'ok', 'value' => modelDecimalString($decimal)];
            })(),

            'decimal.from_float' => (function () use ($input): array {
                $decimal = modelDecimalFromFloat((float) $input['number']);
                return $decimal === null ? ['status' => 'error'] : ['status' => 'ok', 'value' => modelDecimalString($decimal)];
            })(),

            'decimal.format' => (function () use ($input): array {
                $decimal = modelDecimalParse((string) $input['text']);
                if ($decimal === null) {
                    return ['status' => 'error'];
                }
                $decimals = array_key_exists('decimals', $input) ? $input['decimals'] : null;
                return [
                    'status' => 'ok',
                    'value' => modelDecimalFormat($decimal, $decimals === null ? null : (int) $decimals, (string) ($input['decimal_separator'] ?? '.'), (string) ($input['thousands_separator'] ?? '')),
                ];
            })(),

            'decimal.compare' => (function () use ($input): array {
                $a = modelDecimalParse((string) $input['a']);
                $b = modelDecimalParse((string) $input['b']);
                if ($a === null || $b === null) {
                    return ['status' => 'error'];
                }
                return ['status' => 'ok', 'value' => modelDecimalCompare($a, $b)];
            })(),

            'number_formatter.format' => [
                'status' => 'ok',
                'value' => NumberFormatter::format(
                    $input['number'],
                    array_key_exists('decimals', $input) ? $input['decimals'] : null,
                    (string) ($input['decimal_separator'] ?? '.'),
                    (string) ($input['thousands_separator'] ?? '')
                ),
            ],

            'validate.invoice' => (function () use ($input): array {
                $inv = new Invoice();
                $omit = (string) $input['omit'];
                if ($omit !== 'id') {
                    $inv->setId('INV-1');
                }
                if ($omit !== 'issue_date') {
                    $inv->setIssueDate(parseDate('2026-01-15'));
                }
                if ($omit === 'invoice_type_code') {
                    $inv->setInvoiceTypeCode(null);
                }
                if ($omit !== 'accounting_supplier_party') {
                    $inv->setAccountingSupplierParty((new AccountingParty())->setParty((new Party())->setName('Acme Example BV')));
                }
                if ($omit !== 'accounting_customer_party') {
                    $inv->setAccountingCustomerParty((new AccountingParty())->setParty((new Party())->setName('Beta Example NV')));
                }
                if ($omit !== 'invoice_lines') {
                    $inv->setInvoiceLines([(new InvoiceLine())->setId('1')->setInvoicedQuantity(1)]);
                }
                if ($omit !== 'legal_monetary_total') {
                    $inv->setLegalMonetaryTotal(new LegalMonetaryTotal());
                }
                $inv->validate();
                return ['status' => 'ok'];
            })(),

            'validate.attachment' => (function () use ($input): array {
                $att = new Attachment();
                match ((string) $input['kind']) {
                    'empty' => null,
                    'base64_no_mime' => $att->setBase64Content('SGVsbG8=', 'hello.txt', null),
                    'missing_file' => $att->setFilePath('/nonexistent/ubl-conformance-missing-file.pdf'),
                    default => throw new InvalidArgumentException('Unknown attachment kind'),
                };
                $att->validate();
                return ['status' => 'ok'];
            })(),

            'validate.billing_reference' => (function (): array {
                (new BillingReference())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.invoice_document_reference' => (function (): array {
                (new InvoiceDocumentReference())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.invoice_period' => (function (): array {
                (new InvoicePeriod())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.order_line_reference' => (function (): array {
                (new OrderLineReference())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.party_tax_scheme' => (function (): array {
                (new PartyTaxScheme())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.settlement_period' => (function (): array {
                (new SettlementPeriod())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.tax_category' => (function (): array {
                (new TaxCategory())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.classified_tax_category' => (function (): array {
                (new ClassifiedTaxCategory())->validate();
                return ['status' => 'ok'];
            })(),

            'validate.tax_subtotal' => (function () use ($input): array {
                $st = new TaxSubTotal();
                $omit = (string) $input['omit'];
                if ($omit !== 'taxable_amount') {
                    $st->setTaxableAmount(100.0);
                }
                if ($omit !== 'tax_amount') {
                    $st->setTaxAmount(21.0);
                }
                if ($omit !== 'tax_category') {
                    $st->setTaxCategory((new TaxCategory())->setId('S'));
                }
                $st->validate();
                return ['status' => 'ok'];
            })(),

            'validate.tax_total' => (function (): array {
                (new TaxTotal())->validate();
                return ['status' => 'ok'];
            })(),

            'write.invoice' => [
                'status' => 'ok',
                'xml' => Generator::invoice(
                    buildDocument($input['document'], 'invoice', $assetsDir),
                    (string) ($input['currency_id'] ?? 'EUR')
                ),
            ],

            'write.credit_note' => (function () use ($input, $assetsDir): array {
                /** @var CreditNote $doc */
                $doc = buildDocument($input['document'], 'credit_note', $assetsDir);
                return [
                    'status' => 'ok',
                    'xml' => Generator::creditNote($doc, (string) ($input['currency_id'] ?? 'EUR')),
                ];
            })(),

            'write.debit_note' => (function () use ($input, $assetsDir): array {
                /** @var DebitNote $doc */
                $doc = buildDocument($input['document'], 'debit_note', $assetsDir);
                return [
                    'status' => 'ok',
                    'xml' => Generator::debitNote($doc, (string) ($input['currency_id'] ?? 'EUR')),
                ];
            })(),

            'read.from_write_case' => (function () use ($input, $generatedWriteXml): array {
                $xml = $generatedWriteXml[(string) $input['write_case_id']];
                $parsed = Reader::ubl()->parse($xml);
                return ['status' => 'ok', 'document' => dumpDocument($parsed)];
            })(),

            'read.raw_xml' => (function () use ($input): array {
                $parsed = Reader::ubl()->parse((string) $input['xml']);
                return ['status' => 'ok', 'document' => dumpDocument($parsed)];
            })(),

            default => throw new InvalidArgumentException("Unknown op: {$op}"),
        };
    } catch (Throwable $e) {
        $message = (string) preg_replace('/called in .*?vendor\//', 'called in vendor/', $e->getMessage());
        return [
            'status' => 'error',
            'exception' => (new ReflectionClass($e))->getShortName(),
            'message' => $message,
        ];
    }
}
