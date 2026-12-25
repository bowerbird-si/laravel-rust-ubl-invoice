//! What XML 1.0 requires of a document and the reader checks itself, because the parser under it
//! reads some of it: the value of a namespace declaration, whitespace between attributes, the target
//! of an instruction, characters in comments and instructions, the shape of the declaration, and the
//! prefix `xmlns`. Each was read before; a corpus of mutated documents showed it.

use laravel_rust_ubl_invoice_core::{Reader, Schema, UblDocument, UblError};

const ROOT: &str = "<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\"";
const CBC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
const CAC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";

/// A line with an amount, which is read only where `cac:` is the aggregate components namespace.
const LINE: &str = "<cac:InvoiceLine><cbc:ID>1</cbc:ID><cbc:LineExtensionAmount currencyID=\"EUR\">1.00</cbc:LineExtensionAmount></cac:InvoiceLine>";

/// An invoice with `inner` as the children of its root.
fn invoice_with(inner: &str) -> String {
    format!("{ROOT} xmlns:cbc=\"{CBC}\" xmlns:cac=\"{CAC}\">{inner}</Invoice>")
}

/// An invoice whose root declares `cac` to the namespace `value`, with one line.
fn cac_is(value: &str) -> String {
    format!(
        "<Invoice xmlns=\"{}\" xmlns:cbc=\"{CBC}\" xmlns:cac=\"{value}\">{LINE}</Invoice>",
        Schema::INVOICE_NS
    )
}

fn parse(xml: &str) -> Result<UblDocument, UblError> {
    Reader::new().parse(xml)
}

/// Reads a document that has to be refused and gives the text of the error.
fn refused(xml: &str) -> String {
    let Err(error) = parse(xml) else {
        panic!("the document is read: {xml:.160}");
    };
    error.to_string()
}

/// The amount of the first line of a document that is read.
fn first_amount(xml: &str) -> Option<String> {
    let UblDocument::Invoice(invoice) = parse(xml).unwrap_or_else(|error| panic!("{xml:.200}: {error}"))
    else {
        panic!("not an invoice: {xml:.200}");
    };
    invoice
        .invoice_lines()
        .and_then(|lines| lines.first())
        .and_then(|line| line.line_extension_amount())
        .map(ToString::to_string)
}

#[test]
fn a_reference_in_a_namespace_declaration_gives_the_same_namespace() {
    // `&#45;` and `&#x2d;` write the hyphen of the name, `&#58;` its colons: the line is in the
    // aggregate components namespace as with the characters themselves.
    assert_eq!(first_amount(&cac_is(CAC)).as_deref(), Some("1"));
    for value in [
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents&#45;2",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents&#x2d;2",
        "urn:oasis&#58;names:specification:ubl:schema:xsd:CommonAggregateComponents-2",
    ] {
        assert_eq!(first_amount(&cac_is(value)).as_deref(), Some("1"), "{value}");
    }
    // The same for the default namespace and for the basic components.
    let default_cac = format!(
        "<i:Invoice xmlns:i=\"{}\" xmlns:cbc=\"{CBC}\" \
         xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents&#45;2\">\
         <InvoiceLine><cbc:ID>1</cbc:ID>\
         <cbc:LineExtensionAmount currencyID=\"EUR\">2.00</cbc:LineExtensionAmount></InvoiceLine></i:Invoice>",
        Schema::INVOICE_NS
    );
    assert_eq!(first_amount(&default_cac).as_deref(), Some("2"));
    let cbc_by_reference = format!(
        "<Invoice xmlns=\"{}\" \
         xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents&#45;2\" \
         xmlns:cac=\"{CAC}\"><cac:InvoiceLine><cbc:ID>1</cbc:ID>\
         <cbc:LineExtensionAmount currencyID=\"EUR\">3.00</cbc:LineExtensionAmount></cac:InvoiceLine></Invoice>",
        Schema::INVOICE_NS
    );
    assert_eq!(first_amount(&cbc_by_reference).as_deref(), Some("3"));
    // A value is read as every attribute value is, and a namespace name with whitespace in it is
    // not a URI: PHP's parser refuses each of these, and the reader refuses them, so that the
    // lines are never looked for in a namespace nothing is in.
    for value in [
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\n",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2&#10;",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2&#32;",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents&#45;2 ",
        "&#32;urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2",
    ] {
        let error = refused(&cac_is(value));
        assert!(
            error.starts_with(
                "XML parse error: the document declares a namespace name that is not a URI (byte "
            ),
            "{value:?}: got {error}"
        );
    }
}

#[test]
fn a_namespace_name_is_a_uri() {
    // The characters PHP's parser, libxml, takes in a namespace name, each measured: a character
    // outside `!` to `~`, and `"` `%` (but an escape of two hexadecimal digits) `<` `>` `^` `` ` ``
    // `{` `|` `}` `\` are refused there. The reader refuses them on the value as it is read, so a
    // reference writes the character. Declared by a prefix or as the default namespace, used or not.
    let not_a_uri = "XML parse error: the document declares a namespace name that is not a URI (byte ";
    let forbidden = "XML parse error: the document holds a character that XML 1.0 does not allow (byte ";
    let (prefix_only, both, default) = (
        " xmlns:p=\"{value}\"/>",
        " xmlns:p=\"{value}\"><p:a/></Invoice>",
        "<Invoice xmlns=\"{value}\"/>",
    );
    for (value, reason) in [
        (" urn:x", not_a_uri),
        ("urn:x ", not_a_uri),
        ("urn:x y", not_a_uri),
        ("urn:x\ty", not_a_uri),
        ("urn:x\ny", not_a_uri),
        ("urn:x\ry", not_a_uri),
        ("urn:x&#9;y", not_a_uri),
        ("urn:x&#10;y", not_a_uri),
        ("urn:x&#13;y", not_a_uri),
        ("urn:x&#32;y", not_a_uri),
        ("urn:x\u{7f}y", not_a_uri),
        ("urn:x\u{e9}y", not_a_uri),
        ("urn:x\u{20ac}y", not_a_uri),
        ("urn:x\u{1f600}y", not_a_uri),
        ("urn:x\u{a0}y", not_a_uri),
        ("urn:x&quot;y", not_a_uri),
        ("urn:x&lt;y", not_a_uri),
        ("urn:x>y", not_a_uri),
        ("urn:x^y", not_a_uri),
        ("urn:x`y", not_a_uri),
        ("urn:x{y", not_a_uri),
        ("urn:x|y", not_a_uri),
        ("urn:x}y", not_a_uri),
        ("urn:x\\y", not_a_uri),
        ("urn:x%y", not_a_uri),
        ("urn:x%4y", not_a_uri),
        ("urn:x%4gy", not_a_uri),
        ("urn:x%", not_a_uri),
        // A character XML 1.0 does not allow is refused before the name is looked at.
        ("urn:x\u{b}y", forbidden),
        ("urn:x\u{1f}y", forbidden),
    ] {
        for xml in [
            format!("{ROOT}{prefix_only}").replace("{value}", value),
            format!("{ROOT}{both}").replace("{value}", value),
            default.replace("{value}", value),
        ] {
            let error = refused(&xml);
            assert!(error.starts_with(reason), "{value:?}: {xml:.120}: got {error}");
        }
    }
    // Every other character of `!` to `~` is read, an escape too. `[` and `]` are read here where
    // libxml refuses them outside the host of a URL, as in `urn:x[y`: that is the difference left in
    // a namespace name, and libxml reads `http://[::1]/y` too.
    // The default namespace is declared on an element inside the document: on the root it would
    // make the document one of another kind.
    for value in [
        "urn:x",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2",
        "http://example/x?q=1#f",
        "/",
        "urn:x!#$'()*+,-.:;=@_~y",
        "urn:x%41y",
        "urn:x%2fy",
        "urn:x[y",
        "urn:x]y",
        "http://[::1]/y",
    ] {
        for xml in [
            format!("{ROOT}{prefix_only}").replace("{value}", value),
            format!("{ROOT}{both}").replace("{value}", value),
            invoice_with("<a xmlns=\"{value}\"/>").replace("{value}", value),
        ] {
            parse(&xml).unwrap_or_else(|error| panic!("{value:?}: {xml:.160}: {error}"));
        }
    }
    // `xmlns=""` takes the default namespace away: the default namespace may have no name.
    let xml = invoice_with("<InvoiceLine xmlns=\"\"/><cbc:Note/>");
    let UblDocument::Invoice(invoice) = parse(&xml).expect("the default namespace taken away") else {
        panic!("not an invoice");
    };
    assert_eq!(invoice.invoice_lines().map(<[_]>::len), Some(0));
}

/// A binding is checked on the value as it is read. The parser under the reader used to check the
/// prefix `xml` on the value as it was written, so a slash written as a reference was refused.
#[test]
fn the_prefix_xml_is_bound_to_its_namespace_however_it_is_written() {
    for value in [
        "http://www.w3.org/XML/1998/namespace",
        "http://www.w3.org/XML/1998&#47;namespace",
        "http://www.w3.org/XML/1998&#x2f;namespace",
        "http&#58;//www.w3.org/XML/1998/namespace",
    ] {
        let xml = format!("{ROOT} xmlns:xml=\"{value}\" xml:lang=\"nl\"/>");
        parse(&xml).unwrap_or_else(|error| panic!("{value}: {error}"));
    }
}

#[test]
fn two_attributes_may_not_have_one_name_in_one_namespace() {
    // Whatever prefixes write them: the namespace recommendation forbids it, and PHP's parser
    // refuses the document.
    let twice = "XML parse error: the document has two attributes with one name in one namespace, which XML forbids (byte ";
    for attributes in [
        "xmlns:p=\"u:x\" xmlns:q=\"u:x\" p:a=\"1\" q:a=\"2\"",
        "xmlns:p=\"u:x\" xmlns:q=\"u:x\" p:a=\"1\" q:a=\"2\" q:b=\"3\"",
        "p:a=\"1\" q:a=\"2\" xmlns:p=\"u:x\" xmlns:q=\"u:x\"",
        "p:a=\"1\" q:a=\"2\" r:b=\"3\" s:b=\"4\" xmlns:p=\"u:x\" xmlns:q=\"u:x\" xmlns:r=\"u:y\" xmlns:s=\"u:y\"",
    ] {
        let error = refused(&format!("{ROOT} {attributes}/>"));
        assert!(error.starts_with(twice), "{attributes}: got {error}");
    }
    let error = refused(&invoice_with(
        "<cbc:ID xmlns:p=\"u:x\" xmlns:q=\"u:x\" p:a=\"1\" q:a=\"2\">INV-1</cbc:ID>",
    ));
    assert!(error.starts_with(twice), "got {error}");
    // Two declarations of one long name, and of two that differ in the last byte: the attributes are
    // compared by what the namespaces are, which tells the two apart.
    for (other, reason) in [("", twice), ("b", "")] {
        let long = "a".repeat(100_000);
        let xml =
            format!("{ROOT} xmlns:p=\"urn:x:{long}\" xmlns:q=\"urn:x:{long}{other}\" p:a=\"1\" q:a=\"2\"/>");
        if reason.is_empty() {
            parse(&xml).expect("two namespaces that differ in one byte are two");
        } else {
            let error = refused(&xml);
            assert!(error.starts_with(reason), "got {error}");
        }
    }
    // Another name in one namespace, one name in two namespaces, and a name without a prefix,
    // which is in no namespace.
    for attributes in [
        "xmlns:p=\"u:x\" xmlns:q=\"u:x\" p:a=\"1\" q:b=\"2\"",
        "xmlns:p=\"u:x\" xmlns:q=\"u:y\" p:a=\"1\" q:a=\"2\"",
        "xmlns:p=\"u:x\" p:a=\"1\" a=\"2\"",
        "xmlns:p=\"u:x\" p:a=\"1\" p:b=\"2\"",
    ] {
        parse(&format!("{ROOT} {attributes}/>")).unwrap_or_else(|error| panic!("{attributes}: {error}"));
    }
}

#[test]
fn a_namespace_declaration_is_refused_like_every_attribute_value() {
    // Refused all: by the reader where it says why, and before that by the parser under it for a
    // reference that is not valid, markup or a forbidden character in the value.
    for (value, reason) in [
        ("urn:x&#+65;y", ""),
        ("urn:x&#xZ;y", ""),
        ("urn:x&#0;y", ""),
        ("urn:x&#xD800;y", ""),
        ("urn:x&;y", ""),
        ("urn:x&lt", ""),
        ("urn:x<!-- -->y", ""),
        ("urn:x<!DOCTYPE a>y", ""),
        ("urn:x<![CDATA[y]]>", ""),
        ("urn:x\u{0}y", ""),
        ("urn:x\u{b}y", ""),
        ("urn:x\u{1f}y", ""),
        ("urn:x\u{fffe}y", ""),
    ] {
        for xml in [
            format!("{ROOT} xmlns:p=\"{value}\"/>"),
            format!("{ROOT} xmlns=\"{value}\" xmlns:cbc=\"{CBC}\"/>"),
            format!("{}<p:a xmlns:p=\"{value}\"/></Invoice>", invoice_with("")),
        ] {
            let error = refused(&xml);
            assert!(
                reason.is_empty() || error.contains(reason),
                "{value:?}: got {error}"
            );
        }
    }
}

#[test]
fn a_prefix_is_not_declared_with_an_empty_namespace_name() {
    // PHP refuses it too, with or without an element that uses the prefix.
    for xml in [
        format!("{ROOT} xmlns:p=\"\"/>"),
        format!("{ROOT} xmlns:p=\"\" xmlns:q=\"urn:q\"/>"),
        format!("{}<a xmlns:p=\"\"/></Invoice>", invoice_with("")),
        format!("{ROOT} xmlns:p=\"\"><p:a/></Invoice>"),
        format!("{ROOT} xmlns:p=\"urn:p\"><a xmlns:p=\"\"/></Invoice>"),
    ] {
        let error = refused(&xml);
        assert!(
            error.starts_with(
                "XML parse error: the document declares a namespace prefix with an empty namespace name"
            ),
            "got {error}"
        );
    }
    // The default namespace may be taken away, as `xmlns=""` does: the element after it is in none,
    // and is not a line.
    // Neither line is in the aggregate components namespace: one is in none, one in the invoice's.
    let xml = format!(
        "{ROOT} xmlns:cbc=\"{CBC}\" xmlns:cac=\"{CAC}\"><cbc:ID>INV-1</cbc:ID><InvoiceLine xmlns=\"\"/>\
         <InvoiceLine><cbc:ID>1</cbc:ID>\
         <cbc:LineExtensionAmount currencyID=\"EUR\">1.00</cbc:LineExtensionAmount></InvoiceLine></Invoice>"
    );
    let UblDocument::Invoice(invoice) = parse(&xml).expect("read") else {
        panic!("not an invoice");
    };
    assert_eq!(invoice.invoice_lines().map(<[_]>::len), Some(0));
    assert_eq!(invoice.id(), Some("INV-1"));
}

#[test]
fn markup_does_not_start_in_an_attribute_value() {
    // The reason where the reader gives its own; the others the parser under it refuses first.
    for (attributes, reason) in [
        ("a=\"x<y\"", ""),
        ("a=\"<\"", "an attribute value with a < in it"),
        ("a=\"x<\"", "an attribute value with a < in it"),
        ("a=\"x<\" b=\"1\"", "an attribute value with a < in it"),
        ("a=\"<!-- c -->\"", ""),
        ("a=\"<![CDATA[x]]>\"", ""),
        ("xmlns:p=\"urn:x<\"", "an attribute value with a < in it"),
    ] {
        let xml = format!("{ROOT} {attributes}/>");
        let error = refused(&xml);
        assert!(
            reason.is_empty() || error.starts_with(&format!("XML parse error: {reason} (byte ")),
            "{xml:.200}: got {error}"
        );
    }
    let error = refused("<Invoice xmlns=\"urn:x<\"/>");
    assert!(
        error.starts_with("XML parse error: an attribute value with a < in it (byte "),
        "got {error}"
    );
    // `&lt;` is a character, and allowed in the value of an attribute. A namespace name may not
    // hold it: it is not a URI then, as PHP's parser reads it (`a_namespace_name_is_a_uri`).
    parse(&invoice_with("<cbc:ID a=\"&lt;\">INV-1</cbc:ID>")).expect("a reference to < is a character");
    let error = refused(&format!(
        "{ROOT} xmlns:p=\"urn:x&lt;y\" xmlns:cbc=\"{CBC}\"><p:a/></Invoice>"
    ));
    assert!(
        error.starts_with("XML parse error: the document declares a namespace name that is not a URI (byte "),
        "got {error}"
    );
    let error = refused(&cac_is(&format!("{CAC}&lt;")));
    assert!(
        error.starts_with("XML parse error: the document declares a namespace name that is not a URI (byte "),
        "got {error}"
    );
}

#[test]
fn whitespace_separates_attributes_and_an_instruction_target_is_a_name() {
    let no_space = "malformed attribute: no whitespace before an attribute";
    let not_a_name = "the document has a name that is not an XML name";
    for (xml, reason) in [
        (format!("{ROOT} a=\"1\"b=\"2\"/>"), no_space),
        (format!("{ROOT} a=\"1\" b=\"2\"c=\"3\"/>"), no_space),
        (invoice_with("<cbc:ID a=\"1\"b=\"2\">INV-1</cbc:ID>"), no_space),
        (
            format!("{ROOT}><a xmlns:p=\"urn:p\"p:x=\"1\"/></Invoice>"),
            no_space,
        ),
        (invoice_with("<a b='1'c=\"2\"/>"), no_space),
        ("<?pi&amp; x?>".to_owned() + &invoice_with(""), not_a_name),
        ("<?pi= x?>".to_owned() + &invoice_with(""), not_a_name),
        ("<?pi' x?>".to_owned() + &invoice_with(""), not_a_name),
        ("<?pi<!-- x?>".to_owned() + &invoice_with(""), not_a_name),
        (invoice_with("<?pi&amp; x?>"), not_a_name),
    ] {
        let error = refused(&xml);
        assert!(
            error.starts_with(&format!("XML parse error: {reason} (byte ")),
            "{xml:.200}: got {error}"
        );
    }
    // Whitespace of XML in any amount, and a quote of either kind; an instruction with no text or
    // with text after whitespace, even text that looks like markup.
    for xml in [
        format!("{ROOT} a=\"1\"  b='2'\tc=\"3\"\n/>"),
        format!("{ROOT} a = \"1\"/>"),
        format!("{ROOT}\ta=\"1\"/>"),
        invoice_with("<a b = '1'  c=\"2\"/>"),
        ("<?pi?>".to_owned() + &invoice_with("")),
        ("<?pi x?>".to_owned() + &invoice_with("")),
        ("<?pi x=\"y\"?>".to_owned() + &invoice_with("")),
        ("<?pi <!-- ?>".to_owned() + &invoice_with("")),
        ("<?xml-stylesheet href=\"a\"?>".to_owned() + &invoice_with("")),
        ("<?xmlversion version=\"1.0\"?>".to_owned() + &invoice_with("")),
        ("<?p-i.x_y?>".to_owned() + &invoice_with("")),
        ("<?pi?><?pi x?>".to_owned() + &invoice_with("")),
    ] {
        parse(&xml).unwrap_or_else(|error| panic!("{xml:.120}: {error}"));
    }
}

#[test]
fn forbidden_characters_are_refused_in_comments_instructions_and_the_declaration() {
    let forbidden = "the document holds a character that XML 1.0 does not allow";
    for (head, reason) in [
        ("<?pi \u{0}?>", forbidden),
        ("<?pi \u{b}?>", forbidden),
        ("<?pi \u{c}?>", forbidden),
        ("<?pi \u{1f}?>", forbidden),
        ("<?pi \u{fffe}?>", forbidden),
        ("<!-- \u{0} -->", forbidden),
        ("<!-- \u{1} -->", forbidden),
        ("<!-- \u{c} -->", forbidden),
        ("<!-- a -- b -->", "ill-formed XML"),
        ("<?xml\u{0} version=\"1.0\"?>", forbidden),
        ("<?xml\u{c} version=\"1.0\"?>", forbidden),
        ("<?xml version=\"1.0\"\u{0} encoding=\"utf-8\"?>", forbidden),
        ("<?xml version=\"1.0\" encoding=\"utf\u{b}-8\"?>", forbidden),
    ] {
        let error = refused(&(head.to_owned() + &invoice_with("")));
        assert!(error.contains(reason), "{head:?}: got {error}");
        assert!(error.ends_with(')'), "the offset is named: {error}");
    }
    // U+007F is allowed by XML 1.0, although the standard discourages it.
    for xml in [
        "<?pi \u{7f}?>".to_owned() + &invoice_with(""),
        "<!-- \u{7f} -->".to_owned() + &invoice_with(""),
        invoice_with("<cbc:Note>\u{7f}</cbc:Note>"),
    ] {
        parse(&xml).expect("U+007F is allowed");
    }
}

#[test]
fn the_prefix_xmlns_is_reserved_and_an_instruction_target_is_a_name() {
    let not_a_name = "the document has a name that is not an XML name";
    for (xml, reason) in [
        (
            format!("{ROOT}><xmlns:a/></Invoice>"),
            "the document uses the namespace prefix xmlns, which is reserved",
        ),
        (
            format!(
                "{}<a xmlns:xmlns=\"{XMLNS_NAMESPACE}\"/></Invoice>",
                invoice_with("")
            ),
            "a reserved namespace prefix",
        ),
        ("<?xml: x?>".to_owned() + &invoice_with(""), not_a_name),
        ("<?xml:?>".to_owned() + &invoice_with(""), not_a_name),
        ("<?p:i x?>".to_owned() + &invoice_with(""), not_a_name),
        ("<?1pi x?>".to_owned() + &invoice_with(""), not_a_name),
        // The name of the declaration with anything but whitespace after it is no declaration.
        (
            "<?xml?>".to_owned() + &invoice_with(""),
            "malformed XML declaration",
        ),
        (
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>".to_owned()
                + &invoice_with("")
                + "<?xml version=\"1.0\"?>",
            "an XML declaration must come first",
        ),
    ] {
        let error = refused(&xml);
        assert!(error.contains(reason), "got {error}");
    }
    // The name of the declaration is reserved in every spelling, before the root or in it. PHP
    // refuses `<?xmL version="1.0"?>`; each of these was read as an instruction.
    for xml in [
        "<?xmL version=\"1.0\"?>".to_owned() + &invoice_with(""),
        "<?XML version=\"1.0\"?>".to_owned() + &invoice_with(""),
        "<?Xml?>".to_owned() + &invoice_with(""),
        invoice_with("<?xMl x?>"),
        invoice_with("") + "<?XML x?>",
    ] {
        let error = refused(&xml);
        assert!(
            error.starts_with(
                "XML parse error: a processing instruction has the reserved target xml, in another case (byte "
            ),
            "{xml:.80}: got {error}"
        );
    }
    // A name may be the bare `xmlns`, and a prefix may begin with those letters or with `xml`.
    for xml in [
        format!("{ROOT}><xmlns/></Invoice>"),
        format!("{ROOT} xmlns:xmlnsfoo=\"urn:x\" xmlnsfoo:a=\"1\"><xmlnsfoo:b/></Invoice>"),
        format!("{ROOT} xmlns:XML=\"urn:x\"><XML:b/></Invoice>"),
        format!("{ROOT} xmlns:xmlfoo=\"urn:x\"><xmlfoo:b xml:lang=\"nl\"/></Invoice>"),
        format!("{ROOT} xmlns:xml=\"{XML_NAMESPACE}\" xml:space=\"preserve\"/>"),
    ] {
        parse(&xml).unwrap_or_else(|error| panic!("{xml:.160}: {error}"));
    }
    // A declaration that binds a reserved name is refused on the value it declares, reference or not.
    for xml in [
        format!("{ROOT} xmlns:foo=\"{XML_NAMESPACE}\"/>"),
        format!("{ROOT} xmlns:foo=\"{}\"/>", XML_NAMESPACE.replace(':', "&#58;")),
        format!("{ROOT} xmlns:foo=\"{XMLNS_NAMESPACE}\"/>"),
        format!(
            "{ROOT} xmlns:foo=\"{}\"/>",
            XMLNS_NAMESPACE.replace("http://", "http&#58;&#47;&#47;")
        ),
        format!("<Invoice xmlns=\"{XMLNS_NAMESPACE}\"/>"),
        format!("{ROOT} xmlns:xml=\"urn:x\"/>"),
        format!("{ROOT} xmlns:xml=\"urn&#58;x\"/>"),
        format!("{ROOT} xmlns:xmlns=\"urn:x\"/>"),
    ] {
        let error = refused(&xml);
        assert!(error.contains("a reserved namespace prefix"), "got {error}");
    }
}

#[test]
fn a_declaration_of_an_element_is_in_scope_over_its_whole_start_tag() {
    // The namespace recommendation: a declaration applies to the whole of the element that carries
    // it, so an attribute may come before the declaration of its prefix. libxml, expat and Go read
    // these; each was refused as a prefix that is not declared.
    for xml in [
        format!("{ROOT} a:b=\"1\" a:c=\"2\" xmlns:a=\"u\"/>"),
        format!("{ROOT} a=\"1\" a:b=\"2\" xmlns:a=\"u\"/>"),
        format!("{ROOT} a:b=\"1\" xmlns:c=\"v\" xmlns:a=\"u\"/>"),
        invoice_with("<a p:x=\"1\" xmlns:p=\"urn:p\"/>"),
        invoice_with("<a p:x=\"1\" q:y=\"2\" xmlns:q=\"urn:q\" xmlns:p=\"urn:p\"/>"),
    ] {
        parse(&xml).unwrap_or_else(|error| panic!("{xml:.160}: {error}"));
    }
    let xml = invoice_with("<cbc:ID p:x=\"1\" xmlns:p=\"urn:p\">INV-1</cbc:ID>");
    let UblDocument::Invoice(invoice) = parse(&xml).expect("the declaration comes after the attribute")
    else {
        panic!("not an invoice");
    };
    assert_eq!(invoice.id(), Some("INV-1"));
    // Only the declarations of the element itself count: those of the element before or of a child
    // do not, and a prefix that nothing declares is an error wherever the others are.
    for xml in [
        format!("{ROOT}><a xmlns:p=\"urn:p\"/><a p:x=\"1\"/></Invoice>"),
        invoice_with("<a p:x=\"1\"><b xmlns:p=\"urn:p\"/></a>"),
        invoice_with("<a p:x=\"1\" q:y=\"2\" xmlns:p=\"urn:p\"/>"),
        format!("{ROOT} a:b=\"1\" xmlns:c=\"urn:x\"/>"),
    ] {
        let error = refused(&xml);
        assert!(
            error.starts_with(
                "XML parse error: the document uses a namespace prefix that is not declared (byte "
            ),
            "{xml:.160}: got {error}"
        );
    }
}

/// The names are those of XML 1.0 Fifth Edition, which libxml reads: a character of the planes 1
/// to 14 may start a name, and U+0387 may too. Expat and Go's `encoding/xml` have the tables of the
/// Fourth Edition and refuse these.
#[test]
fn names_follow_the_fifth_edition() {
    for inner in [
        "<\u{10000}>EUR</\u{10000}>",
        "<\u{1f600}>EUR</\u{1f600}>",
        "<\u{effff}>EUR</\u{effff}>",
        "<\u{387}>EUR</\u{387}>",
        "<a\u{1f600}/>",
        "<\u{30fb}a/>",
        "<a\u{b7}b\u{300}/>",
        "<\u{f900}/>",
    ] {
        parse(&invoice_with(inner)).unwrap_or_else(|error| panic!("{inner:?}: {error}"));
    }
    let xml = invoice_with("<cbc:ID \u{387}a=\"1\" a\u{1f600}=\"2\">INV-1</cbc:ID>");
    let UblDocument::Invoice(invoice) = parse(&xml).expect("attribute names of the Fifth Edition") else {
        panic!("not an invoice");
    };
    assert_eq!(invoice.id(), Some("INV-1"));
    // U+0300 is a name character only, a character of plane 15 is none, as in the Fourth Edition.
    for inner in [
        "<\u{300}a/>",
        "<\u{f0000}/>",
        "<-a/>",
        "<.a/>",
        "<1a/>",
        "<a:b:c/>",
        "<a\u{f0000}/>",
    ] {
        let error = refused(&invoice_with(inner));
        assert!(
            error.contains("a name that is not an XML name"),
            "{inner:?}: got {error}"
        );
    }
}

#[test]
fn the_declaration_has_one_shape() {
    for head in [
        "<?xml version=\"1.0\"?>",
        "<?xml version=\"1.0\" ?>",
        "<?xml version='1.0'?>",
        "<?xml version = \"1.0\"?>",
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>",
        "<?xml version=\"1.0\" encoding='Utf-8'?>",
        "<?xml version=\"1.0\" encoding=\"utf8\"?>",
        "<?xml version=\"1.0\"  encoding=\"utf-8\"   ?>",
        "<?xml\tversion=\"1.0\"\nencoding=\"utf-8\"\r?>",
        "<?xml version=\"1.0\" standalone=\"yes\"?>",
        "<?xml version=\"1.0\" standalone=\"no\"?>",
        "<?xml version=\"1.0\" encoding=\"utf-8\" standalone=\"yes\"?>",
        "\u{feff}<?xml version=\"1.0\"?>",
        "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>",
        "\u{feff}",
        "\u{feff}\n",
        "\u{feff}\r\n",
    ] {
        parse(&(head.to_owned() + &invoice_with(""))).unwrap_or_else(|error| panic!("{head:?}: {error}"));
    }
    let malformed = "XML parse error: malformed XML declaration (byte ";
    let unsupported = "unsupported XML version or encoding: only XML 1.0 in UTF-8 is read";
    let not_first = "XML parse error: an XML declaration must come first in the document (byte ";
    for (xml, error) in [
        ("<?xml version=\"1.1\"?>".to_owned(), unsupported),
        ("<?xml version=\"2.0\"?>".to_owned(), unsupported),
        (
            "<?xml version=\"1.0\" encoding=\"utf-16\"?>".to_owned(),
            unsupported,
        ),
        (
            "<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>".to_owned(),
            unsupported,
        ),
        (
            "<?xml version=\"1.0\" encoding=\"us-ascii\"?>".to_owned(),
            unsupported,
        ),
        ("<?xml?>".to_owned(), malformed),
        ("<?xml version=\"1.0\"encoding=\"utf-8\"?>".to_owned(), malformed),
        // XML 1.0 requires the whitespace between the parts; libxml reads this one.
        (
            "<?xml version=\"1.0\" encoding=\"utf-8\"standalone=\"yes\"?>".to_owned(),
            malformed,
        ),
        ("<?xml version=\"1.0\" foo=\"1\"?>".to_owned(), malformed),
        (
            "<?xml version=\"1.0\" standalone=\"yes\" encoding=\"utf-8\"?>".to_owned(),
            malformed,
        ),
        (
            "<?xml version=\"1.0\" standalone=\"maybe\"?>".to_owned(),
            malformed,
        ),
        ("<?xml version=\"1.0\" standalone?>".to_owned(), malformed),
        ("<?xml version=\"1.0\" encoding?>".to_owned(), malformed),
        ("<?xml version=\"1.0\" encoding=\"\"?>".to_owned(), malformed),
        (
            "<?xml version=\"1.0\" encoding=\"utf-8 \"?>".to_owned(),
            malformed,
        ),
        ("<?xml version=\"1.0\" encoding=\"8utf\"?>".to_owned(), malformed),
        (
            "<?xml version=\"1.0\"CDATA encoding=\"utf-8\"?>".to_owned(),
            malformed,
        ),
        (
            "<?xml version=\"1.0\" encoding=\"utf-8\" x?>".to_owned(),
            malformed,
        ),
        (
            "<?xml version=\"1.0\" encoding=\"utf-8\" standalone=\"yes\" y=\"1\"?>".to_owned(),
            malformed,
        ),
        (
            "<?xml version=\"1.0\" standalone=\"no\" standalone=\"yes\"?>".to_owned(),
            malformed,
        ),
        ("<?xml version=1.0?>".to_owned(), malformed),
        ("<?xml Version=\"1.0\"?>".to_owned(), malformed),
        ("<?xml encoding=\"utf-8\" version=\"1.0\"?>".to_owned(), malformed),
        (
            " \u{feff}".to_owned(),
            "XML parse error: the document has content outside the root element (byte ",
        ),
        (
            "\n\u{feff}".to_owned(),
            "XML parse error: the document has content outside the root element (byte ",
        ),
        ("\n<?xml version=\"1.0\"?>".to_owned(), not_first),
        (" <?xml version=\"1.0\"?>".to_owned(), not_first),
        (
            "\u{feff}<?xml version=\"1.0\"?><?xml version=\"1.0\"?>".to_owned(),
            not_first,
        ),
    ] {
        let whole = xml.clone() + &invoice_with("");
        let message = refused(&whole);
        assert!(message.starts_with(error), "{xml:?}: got {message}");
    }
    let message = refused(&(invoice_with("") + "<?xml version=\"1.0\"?>"));
    assert!(message.starts_with(not_first), "got {message}");
}

/// Every prefix of a document is refused, whichever character it is cut after: a document that
/// ends inside a comment, an instruction, a tag, a reference or a CDATA section is not complete.
#[test]
fn every_prefix_of_a_document_is_refused() {
    let document = format!(
        "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- c --><?pi x?>{}",
        invoice_with(
            "<cbc:ID>INV&amp;1<![CDATA[<]]><!-- d --><?pi e?></cbc:ID>\
             <cac:InvoiceLine><cbc:ID>1</cbc:ID>\
             <cbc:InvoicedQuantity unitCode=\"H87\">2</cbc:InvoicedQuantity></cac:InvoiceLine>"
        )
    );
    parse(&document).expect("the whole document is read");
    let mut prefixes = 0;
    for end in document.char_indices().map(|(at, _)| at).skip(1) {
        assert!(parse(&document[..end]).is_err(), "read up to byte {end}");
        prefixes += 1;
    }
    assert!(prefixes > 400, "{prefixes} prefixes");
}
