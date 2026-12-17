#![allow(clippy::unnecessary_lazy_evaluations)]

use crate::components::*;
use crate::error_translator::translate_domain_error;
use crate::formatting::{
    currency_symbol_for_label, format_decimal_for_input, parse_decimal_input,
    DecimalInputParseError,
};
use crate::i18n::{use_locale, Locale};
use crate::t;
use chrono::NaiveDate;
use domain::error::DomainError;
use domain::error_code::ValidationError;
use domain::models::booth::{
    Booth, FeeConfig, OmissionRule, VendorIdOmissionRules, VendorIdValidation,
};
use domain::models::shared::BoothId;
use domain::models::shared::VendorId;
use domain::models::BoothType;
use domain::validation::{validate_digits_only_constraints, validate_regex_pattern};
use leptos::html;
use leptos::prelude::*;
use rust_decimal::Decimal;
use std::collections::HashSet;

/// Form data for creating/editing a booth
#[derive(Clone, Debug)]
pub struct BoothFormData {
    pub booth_type: BoothType,
    pub vendor_name: String,
    pub description: String,
    pub date: String,
    pub participation_fee: String,
    pub sales_fee_percent: String,
    pub rounding_step: String,
    pub amount_stepping: String,
    pub vendor_validation_type: String, // "unrestricted", "digits_only", or "regex"
    pub vendor_validation_regex: String,
    pub vendor_validation_min: String,
    pub vendor_validation_max: String,
    pub vendor_omission_rules: VendorIdOmissionRules,
}

impl Default for BoothFormData {
    fn default() -> Self {
        Self::default_with_locale(Locale::En)
    }
}

impl BoothFormData {
    fn parse_digits_only_config(&self) -> Result<(usize, Option<usize>), DomainError> {
        let min =
            parse_digits_only_field(&self.vendor_validation_min, false)?.ok_or_else(|| {
                DomainError::Validation(ValidationError::DigitsOnlyConstraintInvalidNumber)
            })?;
        let max = parse_digits_only_field(&self.vendor_validation_max, true)?;

        validate_digits_only_constraints(min, max)?;

        Ok((min, max))
    }

    /// Create default form data with locale-aware formatting
    pub fn default_with_locale(locale: Locale) -> Self {
        let today = chrono::Local::now().date_naive();
        let date_str = today.format("%Y-%m-%d").to_string();

        Self {
            booth_type: BoothType::ThirdPartySale,
            vendor_name: String::new(),
            description: String::new(),
            date: date_str,
            participation_fee: format_decimal_for_input(Decimal::ONE, locale, 2),
            sales_fee_percent: format_decimal_for_input(Decimal::from(15), locale, 2),
            rounding_step: format_decimal_for_input(Decimal::new(50, 2), locale, 2),
            amount_stepping: String::new(),
            vendor_validation_type: "digits_only".to_string(),
            vendor_validation_regex: String::new(),
            vendor_validation_min: "1".to_string(),
            vendor_validation_max: String::new(),
            vendor_omission_rules: VendorIdOmissionRules::recommended(),
        }
    }

    /// Create form data from an existing Booth
    pub fn from_booth(booth: &Booth, locale: Locale) -> Self {
        let (validation_type, validation_regex, validation_min, validation_max) =
            match &booth.vendor_id_validation {
                VendorIdValidation::Unrestricted => (
                    "unrestricted".to_string(),
                    String::new(),
                    "1".to_string(),
                    String::new(),
                ),
                VendorIdValidation::DigitsOnly { min, max } => (
                    "digits_only".to_string(),
                    String::new(),
                    min.to_string(),
                    max.map(|value| value.to_string()).unwrap_or_default(),
                ),
                VendorIdValidation::Regex(pattern) => (
                    "regex".to_string(),
                    pattern.clone(),
                    "1".to_string(),
                    String::new(),
                ),
            };

        Self {
            booth_type: booth.booth_type,
            vendor_name: booth
                .direct_sale_vendor_id
                .as_ref()
                .map(|id| id.as_str().to_string())
                .unwrap_or_default(),
            description: booth.description.clone(),
            date: booth.date.format("%Y-%m-%d").to_string(),
            participation_fee: format_decimal_for_input(booth.fees.participation_fee, locale, 2),
            sales_fee_percent: format_decimal_for_input(booth.fees.sales_fee_percent, locale, 2),
            rounding_step: format_decimal_for_input(booth.fees.rounding_step, locale, 2),
            amount_stepping: booth
                .amount_stepping
                .map(|step| format_decimal_for_input(step, locale, 2))
                .unwrap_or_default(),
            vendor_validation_type: validation_type,
            vendor_validation_regex: validation_regex,
            vendor_validation_min: validation_min,
            vendor_validation_max: validation_max,
            vendor_omission_rules: booth.vendor_id_omission_rules.clone(),
        }
    }

    /// Convert form data to domain Booth model
    ///
    /// # Errors
    ///
    /// Returns DomainError if:
    /// - Date string cannot be parsed
    /// - Fee values cannot be parsed to Decimal
    /// - Fee configuration validation fails
    /// - Vendor ID validation configuration is invalid
    pub fn to_booth(&self, _locale: Locale) -> Result<Booth, DomainError> {
        // Parse date
        let date = NaiveDate::parse_from_str(&self.date, "%Y-%m-%d")
            .map_err(|_| DomainError::Validation(ValidationError::DateInvalid))?;

        // Parse fee values using flexible parsing (accepts both comma and dot)
        let participation_fee = parse_decimal_input(&self.participation_fee)
            .map_err(|_| DomainError::Validation(ValidationError::ParticipationFeeInvalid))?;

        let sales_fee_percent = parse_decimal_input(&self.sales_fee_percent)
            .map_err(|_| DomainError::Validation(ValidationError::SalesFeePercentInvalid))?;

        let rounding_step = parse_decimal_input(&self.rounding_step)
            .map_err(|_| DomainError::Validation(ValidationError::RoundingStepInvalid))?;

        let amount_stepping = if self.amount_stepping.trim().is_empty() {
            None
        } else {
            Some(
                parse_decimal_input(&self.amount_stepping)
                    .map_err(|_| DomainError::Validation(ValidationError::AmountSteppingInvalid))?,
            )
        };

        // Create FeeConfig
        let fees = FeeConfig {
            participation_fee,
            sales_fee_percent,
            rounding_step,
        };

        // Parse vendor validation rule
        let vendor_id_validation = match self.vendor_validation_type.as_str() {
            "unrestricted" => VendorIdValidation::Unrestricted,
            "digits_only" => {
                let (min, max) = self.parse_digits_only_config()?;
                VendorIdValidation::DigitsOnly { min, max }
            }
            "regex" => {
                // Validate the regex pattern
                validate_regex_pattern(&self.vendor_validation_regex)?;
                VendorIdValidation::Regex(self.vendor_validation_regex.clone())
            }
            _ => VendorIdValidation::DigitsOnly { min: 1, max: None }, // Default fallback
        };

        let direct_sale_vendor_id = if self.booth_type == BoothType::DirectSale {
            Some(VendorId::new(self.vendor_name.trim().to_string()))
        } else {
            None
        };

        let (fees, vendor_id_validation, vendor_omission_rules) =
            if self.booth_type == BoothType::DirectSale {
                (
                    FeeConfig {
                        participation_fee: Decimal::ZERO,
                        sales_fee_percent: Decimal::ZERO,
                        rounding_step: Decimal::new(1, 2),
                    },
                    VendorIdValidation::Unrestricted,
                    VendorIdOmissionRules::empty(),
                )
            } else {
                self.vendor_omission_rules.validate()?;
                (
                    fees,
                    vendor_id_validation,
                    self.vendor_omission_rules.clone(),
                )
            };

        let mut booth = Booth::new(
            self.description.clone(),
            date,
            fees,
            self.booth_type,
            direct_sale_vendor_id,
        )?;
        booth.vendor_id_validation = vendor_id_validation;
        booth.vendor_id_omission_rules = vendor_omission_rules;
        booth.update_amount_stepping(amount_stepping)?;

        Ok(booth)
    }

    /// Update an existing booth with form data
    ///
    /// # Errors
    ///
    /// Returns DomainError if fee configuration validation fails
    pub fn update_booth(&self, booth: &mut Booth, _locale: Locale) -> Result<(), DomainError> {
        // Parse date
        let date = NaiveDate::parse_from_str(&self.date, "%Y-%m-%d")
            .map_err(|_| DomainError::Validation(ValidationError::DateInvalid))?;

        // Parse fee values using flexible parsing (accepts both comma and dot)
        let participation_fee = parse_decimal_input(&self.participation_fee)
            .map_err(|_| DomainError::Validation(ValidationError::ParticipationFeeInvalid))?;

        let sales_fee_percent = parse_decimal_input(&self.sales_fee_percent)
            .map_err(|_| DomainError::Validation(ValidationError::SalesFeePercentInvalid))?;

        let rounding_step = parse_decimal_input(&self.rounding_step)
            .map_err(|_| DomainError::Validation(ValidationError::RoundingStepInvalid))?;

        let amount_stepping = if self.amount_stepping.trim().is_empty() {
            None
        } else {
            Some(
                parse_decimal_input(&self.amount_stepping)
                    .map_err(|_| DomainError::Validation(ValidationError::AmountSteppingInvalid))?,
            )
        };

        // Create and validate FeeConfig
        let fees = FeeConfig {
            participation_fee,
            sales_fee_percent,
            rounding_step,
        };
        fees.validate_ranges()?;

        // Parse vendor validation rule
        let vendor_id_validation = match self.vendor_validation_type.as_str() {
            "unrestricted" => VendorIdValidation::Unrestricted,
            "digits_only" => {
                let (min, max) = self.parse_digits_only_config()?;
                VendorIdValidation::DigitsOnly { min, max }
            }
            "regex" => {
                // Validate the regex pattern
                validate_regex_pattern(&self.vendor_validation_regex)?;
                VendorIdValidation::Regex(self.vendor_validation_regex.clone())
            }
            _ => VendorIdValidation::DigitsOnly { min: 1, max: None }, // Default fallback
        };

        booth.update_description(self.description.clone());
        booth.date = date;
        booth.update_amount_stepping(amount_stepping)?;

        let direct_sale_vendor_id = if self.booth_type == BoothType::DirectSale {
            Some(VendorId::new(self.vendor_name.trim().to_string()))
        } else {
            None
        };
        booth.update_booth_type(self.booth_type, direct_sale_vendor_id)?;

        if self.booth_type == BoothType::ThirdPartySale {
            booth.update_fees(fees);
            self.vendor_omission_rules.validate()?;
            booth.vendor_id_validation = vendor_id_validation;
            booth.vendor_id_omission_rules = self.vendor_omission_rules.clone();
        }

        Ok(())
    }
}

pub(crate) fn parse_digits_only_field(
    value: &str,
    allow_empty: bool,
) -> Result<Option<usize>, DomainError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return if allow_empty {
            Ok(None)
        } else {
            Err(DomainError::Validation(
                ValidationError::DigitsOnlyConstraintInvalidNumber,
            ))
        };
    }

    trimmed
        .parse::<usize>()
        .map(Some)
        .map_err(|_| DomainError::Validation(ValidationError::DigitsOnlyConstraintInvalidNumber))
}

pub(crate) fn sanitize_digits_only_field(value: &str) -> String {
    value.chars().filter(|c| c.is_ascii_digit()).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DigitsOnlyFieldValidation {
    MinInvalid,
    MaxInvalid,
    MinGreaterThanMax,
}

pub(crate) fn validate_digits_only_form_fields(
    min_input: &str,
    max_input: &str,
) -> Option<DigitsOnlyFieldValidation> {
    let parsed_min = match parse_digits_only_field(min_input, false) {
        Ok(Some(value)) => value,
        Ok(None) | Err(_) => return Some(DigitsOnlyFieldValidation::MinInvalid),
    };

    let parsed_max = match parse_digits_only_field(max_input, true) {
        Ok(value) => value,
        Err(_) => return Some(DigitsOnlyFieldValidation::MaxInvalid),
    };

    if let Err(err) = validate_digits_only_constraints(parsed_min, parsed_max) {
        debug_assert!(matches!(
            err,
            DomainError::Validation(ValidationError::DigitsOnlyMinMaxInvalid { .. })
        ));
        return Some(DigitsOnlyFieldValidation::MinGreaterThanMax);
    }

    None
}

fn digits_only_form_error_messages(
    validation: Option<DigitsOnlyFieldValidation>,
) -> (Option<String>, Option<String>) {
    match validation {
        Some(DigitsOnlyFieldValidation::MinInvalid) => (
            Some(t!("booth.form_errors.positive_number_required")()),
            None,
        ),
        Some(DigitsOnlyFieldValidation::MaxInvalid) => (
            None,
            Some(t!("booth.form_errors.positive_number_required")()),
        ),
        Some(DigitsOnlyFieldValidation::MinGreaterThanMax) => {
            let message = t!("validation.digits_only_min_max_invalid")();
            (Some(message.clone()), Some(message))
        }
        None => (None, None),
    }
}

fn parse_u32_input(value: &str) -> Option<u32> {
    value.trim().parse::<u32>().ok()
}

pub(crate) fn parse_exact_omission_values(input: &str) -> Vec<String> {
    let mut seen = HashSet::new();

    input
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter(|value| seen.insert((*value).to_string()))
        .map(str::to_string)
        .collect()
}

fn omission_rule_type_label(rule: &OmissionRule) -> String {
    match rule {
        OmissionRule::Exact(_) => t!("booth.vendor_omission_type_exact")(),
        OmissionRule::Wildcard(_) => t!("booth.vendor_omission_type_wildcard")(),
        OmissionRule::Regex(_) => t!("booth.vendor_omission_type_regex")(),
        OmissionRule::Range { .. } | OmissionRule::RangeWithStep { .. } => {
            t!("booth.vendor_omission_type_range")()
        }
    }
}

fn omission_rule_value(rule: &OmissionRule) -> String {
    match rule {
        OmissionRule::Exact(value) => value.clone(),
        OmissionRule::Wildcard(pattern) => pattern.as_str().to_string(),
        OmissionRule::Regex(pattern) => pattern.as_str().to_string(),
        OmissionRule::Range { start, end } => format!("{start}-{end}"),
        OmissionRule::RangeWithStep { start, end, step } => format!("{start}-{end} (step {step})"),
    }
}

fn omission_rule_key(index: usize, rule: &OmissionRule) -> String {
    format!(
        "{index}:{}:{}",
        omission_rule_type_label(rule),
        omission_rule_value(rule)
    )
}

/// Booth form component for creating and editing booths
#[component]
pub fn BoothForm(
    /// HTML form id used by modal footer submit button
    form_id: String,
    /// Whether to auto-focus the description field
    #[prop(default = false)]
    autofocus_description: bool,
    /// Initial form data (for editing)
    #[prop(optional)]
    initial_data: Option<BoothFormData>,
    /// Initial tab index (0 = Grundeinstellungen, 1 = Produkte/Validierungsregeln)
    #[prop(default = 0_usize)]
    initial_tab: usize,
    /// Whether the booth_type toggle is locked (≥1 purchase exists)
    #[prop(default = false)]
    booth_type_locked: bool,
    /// Booth id for edit mode (None in create mode — products tab is inactive)
    #[prop(optional)]
    booth_id: Option<BoothId>,
    /// Create mode: in-memory products, saved by the caller together with the booth
    #[prop(optional_no_strip)]
    product_draft: Option<ProductDraft>,
    /// Callback when form is submitted
    on_submit: impl Fn(BoothFormData) + 'static,
) -> impl IntoView {
    let form_data = RwSignal::new(initial_data.unwrap_or_default());
    let active_tab = RwSignal::new(initial_tab);
    let description_input_ref: NodeRef<html::Input> = NodeRef::new();
    // Written by ProductConfigTab, read by the warning banner
    let total_products: RwSignal<usize> = RwSignal::new(0);

    // Individual field signals for Input components
    let booth_type = RwSignal::new(form_data.get_untracked().booth_type);
    let vendor_name = RwSignal::new(form_data.get_untracked().vendor_name);
    let description = RwSignal::new(form_data.get_untracked().description);
    let date = RwSignal::new(form_data.get_untracked().date);

    // Reset active tab when booth_type changes (but not on first render)
    Effect::new(move |prev: Option<BoothType>| {
        let bt = booth_type.get();
        if prev.is_some() {
            active_tab.set(0);
        }
        bt
    });
    let participation_fee = RwSignal::new(form_data.get_untracked().participation_fee);
    let sales_fee_percent = RwSignal::new(form_data.get_untracked().sales_fee_percent);
    let rounding_step = RwSignal::new(form_data.get_untracked().rounding_step);
    let amount_stepping = RwSignal::new(form_data.get_untracked().amount_stepping);
    let vendor_validation_type = RwSignal::new(form_data.get_untracked().vendor_validation_type);
    let vendor_validation_regex = RwSignal::new(form_data.get_untracked().vendor_validation_regex);
    let vendor_validation_min = RwSignal::new(form_data.get_untracked().vendor_validation_min);
    let vendor_validation_max = RwSignal::new(form_data.get_untracked().vendor_validation_max);
    let vendor_omission_rules = RwSignal::new(form_data.get_untracked().vendor_omission_rules);

    let new_omission_rule_type = RwSignal::new("exact".to_string());
    let new_omission_value = RwSignal::new(String::new());
    let new_omission_pattern = RwSignal::new(String::new());
    let new_omission_range_start = RwSignal::new(String::new());
    let new_omission_range_end = RwSignal::new(String::new());
    let new_omission_range_step = RwSignal::new(String::new());
    let omission_help_text = Signal::derive(move || match new_omission_rule_type.get().as_str() {
        "exact" => t!("booth.vendor_omission_help_exact")(),
        "wildcard" => t!("booth.vendor_omission_help_wildcard")(),
        "regex" => t!("booth.vendor_omission_help_regex")(),
        "range" => t!("booth.vendor_omission_help_range")(),
        _ => t!("booth.vendor_omission_help")(),
    });

    // Validation errors
    let (vendor_name_error, set_vendor_name_error) = signal(None::<String>);
    let (description_error, set_description_error) = signal(None::<String>);
    let (date_error, set_date_error) = signal(None::<String>);
    let (participation_fee_error, set_participation_fee_error) = signal(None::<String>);
    let (sales_fee_percent_error, set_sales_fee_percent_error) = signal(None::<String>);
    let (rounding_step_error, set_rounding_step_error) = signal(None::<String>);
    let (amount_stepping_error, set_amount_stepping_error) = signal(None::<String>);
    let (vendor_validation_regex_error, set_vendor_validation_regex_error) = signal(None::<String>);
    let (vendor_validation_min_error, set_vendor_validation_min_error) = signal(None::<String>);
    let (vendor_validation_max_error, set_vendor_validation_max_error) = signal(None::<String>);
    let (vendor_omission_error, set_vendor_omission_error) = signal(None::<String>);

    let basic_tab_has_errors = Signal::derive(move || {
        description_error.get().is_some()
            || date_error.get().is_some()
            || vendor_name_error.get().is_some()
            || participation_fee_error.get().is_some()
            || sales_fee_percent_error.get().is_some()
            || rounding_step_error.get().is_some()
    });
    let validation_tab_has_errors = Signal::derive(move || {
        amount_stepping_error.get().is_some()
            || vendor_validation_regex_error.get().is_some()
            || vendor_validation_min_error.get().is_some()
            || vendor_validation_max_error.get().is_some()
    });
    let omission_tab_has_errors = Signal::derive(move || vendor_omission_error.get().is_some());

    let locale = use_locale();

    // Localized validation messages
    let description_required_msg = t!("booth.form_errors.description_required");
    let description_length_msg = t!("booth.form_errors.description_length");
    let date_required_msg = t!("booth.form_errors.date_required");
    let participation_fee_required_msg = move || {
        let locale_val = locale.get();
        let currency = currency_symbol_for_label(locale_val);
        t!("booth.form_errors.participation_fee_required")().replace("{currency}", currency)
    };
    let sales_fee_required_msg = t!("booth.form_errors.sales_fee_required");
    let rounding_step_required_msg = t!("booth.form_errors.rounding_step_required");
    let cannot_be_negative_msg = t!("booth.form_errors.cannot_be_negative");
    let cannot_exceed_100_msg = t!("booth.form_errors.cannot_exceed_100");
    let invalid_number_format_msg = t!("booth.form_errors.invalid_number_format");
    let max_two_decimals_msg = t!("booth.form_errors.max_two_decimals");

    Effect::new(move |_| {
        if vendor_validation_type.get() != "digits_only" {
            set_vendor_validation_min_error.set(None);
            set_vendor_validation_max_error.set(None);
            return;
        }

        let min_value = vendor_validation_min.get();
        let min_sanitized = sanitize_digits_only_field(&min_value);
        if min_value != min_sanitized {
            vendor_validation_min.set(min_sanitized.clone());
            return;
        }

        let max_value = vendor_validation_max.get();
        let max_sanitized = sanitize_digits_only_field(&max_value);
        if max_value != max_sanitized {
            vendor_validation_max.set(max_sanitized.clone());
            return;
        }

        let (min_error, max_error) = digits_only_form_error_messages(
            validate_digits_only_form_fields(&min_sanitized, &max_sanitized),
        );
        set_vendor_validation_min_error.set(min_error);
        set_vendor_validation_max_error.set(max_error);
    });

    let validate_and_submit = move || {
        // Clear previous errors
        set_vendor_name_error.set(None);
        set_description_error.set(None);
        set_date_error.set(None);
        set_participation_fee_error.set(None);
        set_sales_fee_percent_error.set(None);
        set_rounding_step_error.set(None);
        set_amount_stepping_error.set(None);
        set_vendor_validation_regex_error.set(None);
        set_vendor_validation_min_error.set(None);
        set_vendor_validation_max_error.set(None);
        set_vendor_omission_error.set(None);

        let mut has_errors = false;
        let mut basic_errors = false;
        let mut validation_errors = false;
        let mut omission_errors = false;

        let bt = booth_type.get();

        // Validate vendor_name for DirectSale
        if bt == BoothType::DirectSale {
            let vname = vendor_name.get();
            if vname.trim().is_empty() {
                set_vendor_name_error.set(Some(t!("booth.form_errors.vendor_name_required")()));
                has_errors = true;
                basic_errors = true;
            }
        }

        // Validate description
        let desc = description.get();
        if desc.trim().is_empty() {
            set_description_error.set(Some(description_required_msg()));
            has_errors = true;
            basic_errors = true;
        } else if desc.chars().count() > 200 {
            set_description_error.set(Some(description_length_msg()));
            has_errors = true;
            basic_errors = true;
        }

        // Validate date
        let date_str = date.get();
        if date_str.trim().is_empty() {
            set_date_error.set(Some(date_required_msg()));
            has_errors = true;
            basic_errors = true;
        }

        if bt == BoothType::ThirdPartySale {
            let step = amount_stepping.get();
            if !step.trim().is_empty() {
                match parse_decimal_input(&step) {
                    Ok(val) => {
                        if val <= Decimal::ZERO {
                            set_amount_stepping_error
                                .set(Some(t!("booth.form_errors.positive_number_required")()));
                            has_errors = true;
                            validation_errors = true;
                        }
                    }
                    Err(e) => {
                        let message = if e == DecimalInputParseError::TooManyDecimalPlaces {
                            max_two_decimals_msg()
                        } else {
                            invalid_number_format_msg()
                        };
                        set_amount_stepping_error.set(Some(message));
                        has_errors = true;
                        validation_errors = true;
                    }
                }
            }

            // Validate participation fee using flexible parsing (accepts both comma and dot)
            let part_fee = participation_fee.get();
            if part_fee.trim().is_empty() {
                set_participation_fee_error.set(Some(participation_fee_required_msg()));
                has_errors = true;
                basic_errors = true;
            } else {
                match parse_decimal_input(&part_fee) {
                    Ok(val) => {
                        if val < Decimal::ZERO {
                            set_participation_fee_error.set(Some(cannot_be_negative_msg()));
                            has_errors = true;
                            basic_errors = true;
                        }
                    }
                    Err(e) => {
                        let message = if e == DecimalInputParseError::TooManyDecimalPlaces {
                            max_two_decimals_msg()
                        } else {
                            invalid_number_format_msg()
                        };
                        set_participation_fee_error.set(Some(message));
                        has_errors = true;
                        basic_errors = true;
                    }
                }
            }

            // Validate revenue share percent using flexible parsing (accepts both comma and dot)
            let sales_pct = sales_fee_percent.get();
            if sales_pct.trim().is_empty() {
                set_sales_fee_percent_error.set(Some(sales_fee_required_msg()));
                has_errors = true;
                basic_errors = true;
            } else {
                match parse_decimal_input(&sales_pct) {
                    Ok(val) => {
                        if val < Decimal::ZERO {
                            set_sales_fee_percent_error.set(Some(cannot_be_negative_msg()));
                            has_errors = true;
                            basic_errors = true;
                        } else if val > Decimal::from(100) {
                            set_sales_fee_percent_error.set(Some(cannot_exceed_100_msg()));
                            has_errors = true;
                            basic_errors = true;
                        }
                    }
                    Err(e) => {
                        let message = if e == DecimalInputParseError::TooManyDecimalPlaces {
                            max_two_decimals_msg()
                        } else {
                            invalid_number_format_msg()
                        };
                        set_sales_fee_percent_error.set(Some(message));
                        has_errors = true;
                        basic_errors = true;
                    }
                }
            }

            // Validate rounding step using flexible parsing (accepts both comma and dot)
            let rounding = rounding_step.get();
            if rounding.trim().is_empty() {
                set_rounding_step_error.set(Some(rounding_step_required_msg()));
                has_errors = true;
                basic_errors = true;
            } else {
                match parse_decimal_input(&rounding) {
                    Ok(val) => {
                        if val < Decimal::ZERO {
                            set_rounding_step_error.set(Some(cannot_be_negative_msg()));
                            has_errors = true;
                            basic_errors = true;
                        }
                    }
                    Err(e) => {
                        let message = if e == DecimalInputParseError::TooManyDecimalPlaces {
                            max_two_decimals_msg()
                        } else {
                            invalid_number_format_msg()
                        };
                        set_rounding_step_error.set(Some(message));
                        has_errors = true;
                        basic_errors = true;
                    }
                }
            }

            // Validate vendor ID validation regex pattern if type is "regex"
            let validation_type = vendor_validation_type.get();
            if validation_type == "digits_only" {
                let (min_error, max_error) =
                    digits_only_form_error_messages(validate_digits_only_form_fields(
                        &vendor_validation_min.get(),
                        &vendor_validation_max.get(),
                    ));

                if let Some(message) = min_error {
                    set_vendor_validation_min_error.set(Some(message));
                    has_errors = true;
                    validation_errors = true;
                }

                if let Some(message) = max_error {
                    set_vendor_validation_max_error.set(Some(message));
                    has_errors = true;
                    validation_errors = true;
                }
            } else if validation_type == "regex" {
                let regex_pattern = vendor_validation_regex.get();
                if regex_pattern.trim().is_empty() {
                    set_vendor_validation_regex_error
                        .set(Some(t!("booth.form_errors.regex_pattern_required")()));
                    has_errors = true;
                    validation_errors = true;
                } else {
                    if let Err(e) = validate_regex_pattern(&regex_pattern) {
                        set_vendor_validation_regex_error.set(Some(translate_domain_error(&e)));
                        has_errors = true;
                        validation_errors = true;
                    }
                }
            }

            if let Err(err) = vendor_omission_rules.get().validate() {
                set_vendor_omission_error.set(Some(translate_domain_error(&err)));
                has_errors = true;
                omission_errors = true;
            }
        }

        if has_errors {
            let current_tab = active_tab.get();
            let current_tab_has_errors = if bt == BoothType::DirectSale {
                current_tab == 0 && basic_errors
            } else {
                match current_tab {
                    0 => basic_errors,
                    1 => validation_errors,
                    2 => omission_errors,
                    _ => false,
                }
            };

            if !current_tab_has_errors {
                if basic_errors {
                    active_tab.set(0);
                } else if validation_errors {
                    active_tab.set(1);
                } else if omission_errors {
                    active_tab.set(2);
                }
            }

            return;
        }

        let data = BoothFormData {
            booth_type: bt,
            vendor_name: vendor_name.get(),
            description: description.get(),
            date: date.get(),
            participation_fee: participation_fee.get(),
            sales_fee_percent: sales_fee_percent.get(),
            rounding_step: rounding_step.get(),
            amount_stepping: amount_stepping.get(),
            vendor_validation_type: vendor_validation_type.get(),
            vendor_validation_regex: vendor_validation_regex.get(),
            vendor_validation_min: vendor_validation_min.get(),
            vendor_validation_max: vendor_validation_max.get(),
            vendor_omission_rules: vendor_omission_rules.get(),
        };
        on_submit(data);
    };

    view! {
        <form
            id=form_id
            class="space-y-0"
            on:submit=move |e| {
                e.prevent_default();
                validate_and_submit();
            }
        >
            {move || {
                let current_bt = booth_type.get();
                let tabs = if current_bt == BoothType::DirectSale {
                    vec![
                        TabItem {
                            id: "basic-settings".to_string(),
                            label: Signal::derive(|| t!("booth.tabs.basic_settings")()),
                            has_error: basic_tab_has_errors,
                        },
                        TabItem {
                            id: "products".to_string(),
                            label: Signal::derive(|| t!("booth.tabs.products")()),
                            has_error: Signal::derive(|| false),
                        },
                    ]
                } else {
                    vec![
                        TabItem {
                            id: "basic-settings".to_string(),
                            label: Signal::derive(|| t!("booth.tabs.basic_settings")()),
                            has_error: basic_tab_has_errors,
                        },
                        TabItem {
                            id: "validation-rules".to_string(),
                            label: Signal::derive(|| t!("booth.tabs.validation_rules")()),
                            has_error: validation_tab_has_errors,
                        },
                        TabItem {
                            id: "vendor-omissions".to_string(),
                            label: Signal::derive(|| t!("booth.tabs.vendor_omissions")()),
                            has_error: omission_tab_has_errors,
                        },
                    ]
                };
                view! {
                    // Warning banner: DirectSale with no products (tab-spanning, yellow)
                    {move || {
                        let bt = booth_type.get();
                        let show = bt == BoothType::DirectSale
                            && (booth_id.is_some() || product_draft.is_some())
                            && total_products.get() == 0;
                        show.then(|| view! {
                            <div class="mb-3 rounded-md border border-yellow-300 bg-yellow-50 px-3 py-2 text-sm text-yellow-800">
                                {t!("booth.no_products_warning")()}
                            </div>
                        })
                    }}
                    <TabGroup
                        tabs=tabs
                        active_tab=active_tab
                        children=Box::new(move |tab_index| {
                            let bt = booth_type.get();
                            match (bt, tab_index) {
                                (_, 0) => view! {
                                    <div class="space-y-6">
                                        // BoothType toggle
                                        <div>
                                            <span id="booth-form-type-label" class="mb-2 block text-sm font-medium text-gray-700">
                                                {t!("booth.type_label")()}
                                            </span>
                                            <div role="group" aria-labelledby="booth-form-type-label" class="inline-flex rounded-md border border-gray-300 bg-white overflow-hidden">
                                                <button
                                                    type="button"
                                                    disabled=booth_type_locked
                                                    class=move || {
                                                        let active = booth_type.get() == BoothType::DirectSale;
                                                        let base = "px-4 py-2 min-h-[44px] text-sm font-medium transition-colors focus:outline-none";
                                                        if booth_type_locked {
                                                            format!("{base} cursor-not-allowed opacity-50 {}", if active { "bg-blue-600 text-white" } else { "text-gray-700" })
                                                        } else if active {
                                                            format!("{base} bg-blue-600 text-white")
                                                        } else {
                                                            format!("{base} text-gray-700 hover:bg-gray-50")
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        if !booth_type_locked {
                                                            booth_type.set(BoothType::DirectSale);
                                                        }
                                                    }
                                                >
                                                    {t!("booth.type_direct_sale")()}
                                                </button>
                                                <button
                                                    type="button"
                                                    disabled=booth_type_locked
                                                    class=move || {
                                                        let active = booth_type.get() == BoothType::ThirdPartySale;
                                                        let base = "px-4 py-2 min-h-[44px] text-sm font-medium transition-colors focus:outline-none border-l border-gray-300";
                                                        if booth_type_locked {
                                                            format!("{base} cursor-not-allowed opacity-50 {}", if active { "bg-blue-600 text-white" } else { "text-gray-700" })
                                                        } else if active {
                                                            format!("{base} bg-blue-600 text-white")
                                                        } else {
                                                            format!("{base} text-gray-700 hover:bg-gray-50")
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        if !booth_type_locked {
                                                            booth_type.set(BoothType::ThirdPartySale);
                                                        }
                                                    }
                                                >
                                                    {t!("booth.type_third_party_sale")()}
                                                </button>
                                            </div>
                                            {move || booth_type_locked.then(|| view! {
                                                <p class="mt-1 text-xs text-gray-500">{t!("booth.type_locked_hint")()}</p>
                                            })}
                                        </div>

                                        <div class="grid gap-4 md:grid-cols-2">
                                            <Input
                                                node_ref=description_input_ref
                                                autofocus=autofocus_description
                                                value=description
                                                id="booth-form-description"
                                                name="description"
                                                label=t!("booth.description_label")()
                                                placeholder=t!("booth.description_placeholder")()
                                                required=true
                                                error=description_error
                                            />

                                            <Input
                                                value=date
                                                id="booth-form-date"
                                                name="date"
                                                input_type=crate::components::InputType::Date
                                                label=t!("booth.date_label")()
                                                required=true
                                                error=date_error
                                            />
                                        </div>

                                        {move || {
                                            if booth_type.get() == BoothType::DirectSale {
                                                view! {
                                                    <Input
                                                        value=vendor_name
                                                        id="booth-form-vendor-name"
                                                        name="vendor-name"
                                                        label=t!("booth.vendor_name_label")()
                                                        placeholder=t!("booth.vendor_name_placeholder")()
                                                        required=true
                                                        error=vendor_name_error
                                                    />
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="rounded-lg border border-gray-200 bg-gray-50 p-6">
                                                        <h3 class="mb-4 text-lg font-semibold text-gray-900">
                                                            {t!("booth.fee_configuration_title")()}
                                                        </h3>

                                                        <div class="space-y-4">
                                                            <div class="grid gap-4 md:grid-cols-2">
                                                                <NumberInput
                                                                    value=participation_fee
                                                                    id="booth-form-participation-fee"
                                                                    name="participation-fee"
                                                                    label={
                                                                        let locale_val = locale.get();
                                                                        let currency = currency_symbol_for_label(locale_val);
                                                                        t!("booth.participation_fee")()
                                                                            .replace("{currency}", currency)
                                                                    }
                                                                    placeholder=t!("common.placeholders.decimal_zero")()
                                                                    required=true
                                                                    error=participation_fee_error
                                                                />

                                                                <NumberInput
                                                                    value=sales_fee_percent
                                                                    id="booth-form-sales-fee-percent"
                                                                    name="sales-fee-percent"
                                                                    label=t!("booth.sales_fee_percent")()
                                                                    placeholder=t!("common.placeholders.decimal_zero")()
                                                                    required=true
                                                                    error=sales_fee_percent_error
                                                                />
                                                            </div>

                                                            <div>
                                                                <NumberInput
                                                                    value=rounding_step
                                                                    id="booth-form-rounding-step"
                                                                    name="rounding-step"
                                                                    label=t!("booth.rounding_step")()
                                                                    placeholder=t!("common.placeholders.decimal_half")()
                                                                    required=true
                                                                    error=rounding_step_error
                                                                />
                                                                <p class="mt-1 text-sm text-gray-600">
                                                                    {t!("booth.rounding_step_help")()}
                                                                </p>
                                                            </div>
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            }
                                        }}
                                    </div>
                                }
                                .into_any(),
                                (BoothType::DirectSale, 1) => {
                                    if let Some(bid) = booth_id {
                                        view! {
                                            <ProductConfigTab
                                                booth_id=bid
                                                total_products_out=total_products
                                            />
                                        }.into_any()
                                    } else if let Some(draft) = product_draft {
                                        view! {
                                            <ProductConfigTab
                                                booth_id=draft.booth_id
                                                total_products_out=total_products
                                                draft=draft
                                            />
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="text-center text-sm text-gray-500 py-4">
                                                {t!("product.no_products_hint")()}
                                            </p>
                                        }.into_any()
                                    }
                                },
                                (BoothType::ThirdPartySale, 1) => view! {
                            <div class="space-y-6">
                                <div class="rounded-lg border border-gray-200 bg-gray-50 p-6">
                                    <h3 class="mb-4 text-lg font-semibold text-gray-900">
                                        {t!("booth.amount_validation_title")()}
                                    </h3>

                                    <div>
                                        <NumberInput
                                            value=amount_stepping
                                            id="booth-form-amount-stepping"
                                            name="amount-stepping"
                                            label=t!("booth.amount_stepping")()
                                            placeholder=t!("common.placeholders.decimal_half")()
                                            error=amount_stepping_error
                                        />
                                        <p class="mt-1 text-sm text-gray-600">
                                            {t!("booth.amount_stepping_help")()}
                                        </p>
                                    </div>
                                </div>

                                <div class="rounded-lg border border-gray-200 bg-gray-50 p-6">
                                    <h3 class="mb-4 text-lg font-semibold text-gray-900">
                                        {t!("booth.vendor_validation_title")()}
                                    </h3>
                                    <p class="mb-4 text-sm text-gray-600">
                                        {t!("booth.vendor_validation_description")()}
                                    </p>

                                    <div class="space-y-4">
                                        <div>
                                            <label for="booth-form-vendor-validation-type" class="mb-1 block text-sm font-medium text-gray-700">
                                                {t!("booth.vendor_validation_type_label")()}
                                            </label>
                                            <select
                                                id="booth-form-vendor-validation-type"
                                                name="vendor_validation_type"
                                                class="w-full min-h-[44px] rounded-md border border-gray-300 px-3 py-2 focus:outline-none focus:ring-2 focus:ring-blue-500"
                                                on:change=move |ev| {
                                                    vendor_validation_type.set(event_target_value(&ev));
                                                    set_vendor_validation_regex_error.set(None);
                                                    set_vendor_validation_min_error.set(None);
                                                    set_vendor_validation_max_error.set(None);
                                                }
                                                prop:value=vendor_validation_type
                                            >
                                                <option value="unrestricted" selected=move || vendor_validation_type.get() == "unrestricted">{t!("booth.vendor_validation_unrestricted")()}</option>
                                                <option value="digits_only" selected=move || vendor_validation_type.get() == "digits_only">{t!("booth.vendor_validation_digits_only")()}</option>
                                                <option value="regex" selected=move || vendor_validation_type.get() == "regex">{t!("booth.vendor_validation_regex")()}</option>
                                            </select>
                                        </div>

                                        {move || {
                                            if vendor_validation_type.get() == "digits_only" {
                                                view! {
                                                    <div class="grid gap-4 md:grid-cols-2">
                                                        <div>
                                                            <Input
                                                                value=vendor_validation_min
                                                                id="booth-form-vendor-validation-min"
                                                                name="vendor-validation-min"
                                                                input_type=InputType::Number
                                                                label=t!("booth.vendor_validation_min_label")()
                                                                placeholder="1".to_string()
                                                                required=true
                                                                error=vendor_validation_min_error
                                                            />
                                                            <p class="mt-1 text-sm text-gray-600">
                                                                {t!("booth.vendor_validation_min_help")()}
                                                            </p>
                                                        </div>
                                                        <div>
                                                            <Input
                                                                value=vendor_validation_max
                                                                id="booth-form-vendor-validation-max"
                                                                name="vendor-validation-max"
                                                                input_type=InputType::Number
                                                                label=t!("booth.vendor_validation_max_label")()
                                                                placeholder=t!("booth.vendor_validation_max_placeholder")()
                                                                error=vendor_validation_max_error
                                                            />
                                                            <p class="mt-1 text-sm text-gray-600">
                                                                {t!("booth.vendor_validation_max_help")()}
                                                            </p>
                                                        </div>
                                                    </div>
                                                }
                                                .into_any()
                                            } else if vendor_validation_type.get() == "regex" {
                                                view! {
                                                    <div class="space-y-2">
                                                        <Input
                                                            value=vendor_validation_regex
                                                            id="booth-form-vendor-validation-regex"
                                                            name="vendor-validation-regex"
                                                            label=t!("booth.vendor_validation_regex_pattern")()
                                                            placeholder=r"^V\d{3}$".to_string()
                                                            required=true
                                                            error=vendor_validation_regex_error
                                                        />
                                                        <p class="text-sm text-gray-600">
                                                            {t!("booth.vendor_validation_regex_help")()}
                                                        </p>
                                                    </div>
                                                }
                                                .into_any()
                                            } else {
                                                view! { <div></div> }.into_any()
                                            }
                                        }}
                                    </div>
                                </div>
                            </div>
                        }
                        .into_any(),
                                (_, 2) => view! {
                                    <div class="rounded-lg border border-gray-200 bg-gray-50 p-6">
                                <h3 class="mb-4 text-lg font-semibold text-gray-900">
                                    {t!("booth.vendor_omission_title")()}
                                </h3>
                                <p class="mb-4 text-sm text-gray-600">
                                    {t!("booth.vendor_omission_description")()}
                                </p>

                                <div class="space-y-4">
                                    <div>
                                        <label for="booth-form-omission-type" class="mb-1 block text-sm font-medium text-gray-700">
                                            {t!("booth.vendor_omission_type_label")()}
                                        </label>
                                        <select
                                            id="booth-form-omission-type"
                                            name="omission_type"
                                            class="w-full min-h-[44px] rounded-md border border-gray-300 px-3 py-2 focus:outline-none focus:ring-2 focus:ring-blue-500"
                                            on:change=move |ev| {
                                                new_omission_rule_type.set(event_target_value(&ev));
                                                set_vendor_omission_error.set(None);
                                            }
                                            prop:value=new_omission_rule_type
                                        >
                                            <option value="exact">{t!("booth.vendor_omission_type_exact")()}</option>
                                            <option value="wildcard">{t!("booth.vendor_omission_type_wildcard")()}</option>
                                            <option value="regex">{t!("booth.vendor_omission_type_regex")()}</option>
                                            <option value="range">{t!("booth.vendor_omission_type_range")()}</option>
                                        </select>
                                    </div>

                                    {move || {
                                        match new_omission_rule_type.get().as_str() {
                                            "exact" => view! {
                                                <Input
                                                    value=new_omission_value
                                                    id="booth-form-omission-value"
                                                    name="omission-value"
                                                    label=t!("booth.vendor_omission_value_label")()
                                                    placeholder=t!("booth.vendor_omission_value_placeholder")()
                                                />
                                            }
                                            .into_any(),
                                            "wildcard" => view! {
                                                <Input
                                                    value=new_omission_pattern
                                                    id="booth-form-omission-pattern"
                                                    name="omission_pattern"
                                                    label=t!("booth.vendor_omission_pattern_label")()
                                                    placeholder=t!("booth.vendor_omission_pattern_wildcard_placeholder")()
                                                />
                                            }
                                            .into_any(),
                                            "regex" => view! {
                                                <Input
                                                    value=new_omission_pattern
                                                    id="booth-form-omission-pattern"
                                                    name="omission_pattern"
                                                    label=t!("booth.vendor_omission_pattern_label")()
                                                    placeholder=t!("booth.vendor_omission_pattern_regex_placeholder")()
                                                />
                                            }
                                            .into_any(),
                                            "range" => view! {
                                                <div class="grid gap-4 md:grid-cols-3">
                                                    <Input
                                                        value=new_omission_range_start
                                                        label=t!("booth.vendor_omission_start_label")()
                                                        placeholder="56".to_string()
                                                    />
                                                    <Input
                                                        value=new_omission_range_end
                                                        label=t!("booth.vendor_omission_end_label")()
                                                        placeholder="182".to_string()
                                                    />
                                                    <Input
                                                        value=new_omission_range_step
                                                        label=t!("booth.vendor_omission_step_label")()
                                                        placeholder="6".to_string()
                                                    />
                                                </div>
                                            }
                                            .into_any(),
                                            _ => view! {
                                                <Input
                                                    value=new_omission_value
                                                    id="booth-form-omission-value"
                                                    name="omission-value"
                                                    label=t!("booth.vendor_omission_value_label")()
                                                    placeholder=t!("booth.vendor_omission_value_placeholder")()
                                                />
                                            }
                                            .into_any(),
                                        }
                                    }}

                                    <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                                        <p class="text-sm text-gray-600">{move || omission_help_text.get()}</p>
                                        <Button
                                            on_click=Box::new(move || {
                                                set_vendor_omission_error.set(None);

                                                let next_rules = match new_omission_rule_type.get().as_str() {
                                                    "exact" => {
                                                        let values = parse_exact_omission_values(&new_omission_value.get());
                                                        if values.is_empty() {
                                                            set_vendor_omission_error.set(Some(
                                                                t!("booth.form_errors.vendor_omission_value_required")(),
                                                            ));
                                                            return;
                                                        }
                                                        values
                                                            .into_iter()
                                                            .map(OmissionRule::Exact)
                                                            .collect::<Vec<_>>()
                                                    }
                                                    "wildcard" => {
                                                        let pattern = new_omission_pattern.get().trim().to_string();
                                                        if pattern.is_empty() {
                                                            set_vendor_omission_error.set(Some(
                                                                t!("booth.form_errors.vendor_omission_pattern_required")(),
                                                            ));
                                                            return;
                                                        }
                                                        if pattern.len() > 100 {
                                                            set_vendor_omission_error.set(Some(
                                                                t!("booth.form_errors.vendor_omission_pattern_too_long")(),
                                                            ));
                                                            return;
                                                        }
                                                        vec![OmissionRule::Wildcard(pattern.into())]
                                                    }
                                                    "regex" => {
                                                        let pattern = new_omission_pattern.get().trim().to_string();
                                                        if let Err(err) = validate_regex_pattern(&pattern) {
                                                            set_vendor_omission_error
                                                                .set(Some(translate_domain_error(&err)));
                                                            return;
                                                        }
                                                        vec![OmissionRule::Regex(pattern.into())]
                                                    }
                                                    "range" => {
                                                        let Some(start) = parse_u32_input(&new_omission_range_start.get()) else {
                                                            set_vendor_omission_error.set(Some(
                                                                t!("booth.form_errors.vendor_omission_number_required")(),
                                                            ));
                                                            return;
                                                        };
                                                        let Some(end) = parse_u32_input(&new_omission_range_end.get()) else {
                                                            set_vendor_omission_error.set(Some(
                                                                t!("booth.form_errors.vendor_omission_number_required")(),
                                                            ));
                                                            return;
                                                        };
                                                        if start > end {
                                                            set_vendor_omission_error.set(Some(
                                                                t!("booth.form_errors.vendor_omission_range_invalid")(),
                                                            ));
                                                            return;
                                                        }
                                                        let step_input = new_omission_range_step.get();
                                                        let step_input = step_input.trim();

                                                        if step_input.is_empty() {
                                                            vec![OmissionRule::Range { start, end }]
                                                        } else {
                                                            let Some(step) = parse_u32_input(step_input) else {
                                                                set_vendor_omission_error.set(Some(
                                                                    t!("booth.form_errors.vendor_omission_step_required")(),
                                                                ));
                                                                return;
                                                            };
                                                            if step == 0 {
                                                                set_vendor_omission_error.set(Some(
                                                                    t!("booth.form_errors.vendor_omission_step_invalid")(),
                                                                ));
                                                                return;
                                                            }
                                                            vec![OmissionRule::RangeWithStep { start, end, step }]
                                                        }
                                                    }
                                                    _ => {
                                                        let values = parse_exact_omission_values(&new_omission_value.get());
                                                        if values.is_empty() {
                                                            set_vendor_omission_error.set(Some(
                                                                t!("booth.form_errors.vendor_omission_value_required")(),
                                                            ));
                                                            return;
                                                        }
                                                        values
                                                            .into_iter()
                                                            .map(OmissionRule::Exact)
                                                            .collect::<Vec<_>>()
                                                    }
                                                };

                                                let mut updated_rules = vendor_omission_rules.get();
                                                updated_rules.rules.extend(next_rules);

                                                if let Err(err) = updated_rules.validate() {
                                                    set_vendor_omission_error
                                                        .set(Some(translate_domain_error(&err)));
                                                    return;
                                                }

                                                vendor_omission_rules.set(updated_rules);
                                                new_omission_value.set(String::new());
                                                new_omission_pattern.set(String::new());
                                                new_omission_range_start.set(String::new());
                                                new_omission_range_end.set(String::new());
                                                new_omission_range_step.set(String::new());
                                            })
                                            variant=crate::components::ButtonVariant::Secondary
                                        >
                                            {t!("booth.vendor_omission_add_rule")}
                                        </Button>
                                    </div>

                                    <Show when=move || vendor_omission_error.get().is_some()>
                                        <p class="text-sm text-red-600">
                                            {move || vendor_omission_error.get().unwrap_or_default()}
                                        </p>
                                    </Show>

                                    <div class="space-y-2">
                                        <Show
                                            when=move || !vendor_omission_rules.get().rules.is_empty()
                                            fallback=move || view! {
                                                <p class="text-sm text-gray-500">{t!("booth.vendor_omission_empty")}</p>
                                            }
                                        >
                                            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
                                                <For
                                                    each=move || {
                                                        vendor_omission_rules
                                                            .get()
                                                            .rules
                                                            .into_iter()
                                                            .enumerate()
                                                            .map(|(index, rule)| {
                                                                let key = omission_rule_key(index, &rule);
                                                                (index, key, rule)
                                                            })
                                                    }
                                                    key=|(_, key, _)| key.clone()
                                                    children=move |(_, rule_key, rule)| {
                                                        let type_label = omission_rule_type_label(&rule);
                                                        let value_label = omission_rule_value(&rule);
                                                        let value_label_title = value_label.clone();

                                                        view! {
                                                            <div class="flex h-full flex-col justify-between gap-3 rounded-xl border border-gray-200 bg-white p-4 shadow-sm transition-shadow hover:shadow-md">
                                                                <div class="min-h-[4.5rem] space-y-1">
                                                                    <p class="text-xs font-semibold uppercase tracking-[0.12em] text-gray-500">
                                                                        {type_label}
                                                                    </p>
                                                                    <p
                                                                        class="text-sm font-medium text-gray-800"
                                                                        title=value_label_title
                                                                        style="display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow: hidden;"
                                                                    >
                                                                        {value_label}
                                                                    </p>
                                                                </div>

                                                                <button
                                                                    type="button"
                                                                    class="w-full rounded-md border border-red-200 bg-red-50 px-3 py-2 text-sm font-medium text-red-700 transition-colors hover:border-red-300 hover:bg-red-100 hover:text-red-800"
                                                                    on:click=move |_| {
                                                                        vendor_omission_rules.update(|rules| {
                                                                            if let Some(index) = rules
                                                                                .rules
                                                                                .iter()
                                                                                .enumerate()
                                                                                .find_map(|(index, existing_rule)| {
                                                                                    (omission_rule_key(index, existing_rule) == rule_key)
                                                                                        .then_some(index)
                                                                                })
                                                                            {
                                                                                rules.rules.remove(index);
                                                                            }
                                                                        });
                                                                    }
                                                                >
                                                                    {t!("common.delete")()}
                                                                </button>
                                                            </div>
                                                        }
                                                    }
                                                />
                                            </div>
                                        </Show>
                                    </div>
                                </div>
                            </div>
                        }
                        .into_any(),
                                _ => view! { <div></div> }.into_any(),
                            }
                        })
                    />
                }
            }}
        </form>
    }
}
