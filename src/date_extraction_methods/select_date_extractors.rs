use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use crate::SelectDateExtractorsError;

#[cfg(test)]
use serde_json::json;

const DATE_CONTEXT_INSTRUCTION: &str = "Consider the entire provided state, regardless of how it is structured. Count a reference only if it appears as a standalone date reference or is used as a date in context. The state may contain multiple date references, and parts of one date may appear in separate turns, including answers to clarification questions. Combine components only when the context clearly links them to the same date. Keep distinct dates separate and leave missing components unspecified. Answer yes if any single date reference meets this question's criteria, even when other references do not. Answer no only when none meet the criteria.";

pub(crate) async fn select_date_extractors(
    client: &TypeSafeClient,
    state: impl Into<Value>,
) -> Result<(), SelectDateExtractorsError> {
    let QuestionAnswers {
        contains_date_reference,
        contains_full_absolute_numeric_date,
        contains_numeric_day_and_month: _,
        contains_numeric_month_and_year: _,
        contains_numeric_month_and_written_year: _,
        contains_named_month_numeric_day_and_year: _,
        contains_named_month_and_numeric_day: _,
        contains_named_month_written_ordinal_day_and_numeric_year: _,
        contains_named_month_written_ordinal_day_and_written_year: _,
        contains_named_month_and_written_ordinal_day: _,
        contains_named_month_and_numeric_year: _,
        contains_named_month_and_written_year: _,
        contains_named_month_only: _,
        contains_numeric_month_only: _,
        contains_numeric_year_only: _,
        contains_written_year_only: _,
        contains_numeric_day_of_month_only: _,
        contains_written_ordinal_day_of_month_only: _,
        // place: _,
    } = run_questions(client, state)
        .await
        .map_err(SelectDateExtractorsError)?;

    Ok(())
}

define_questions! {
    contains_date_reference: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain any reference to a calendar date, day, or date-related time period?"),
        criteria: {
            yes: "Either it's a standalone date-related reference, or it is in a context where mentioning date-related is appropriate",
            no: "Even if it looks like a date or date-related reference, it is in a context where it points to something else, like a number, registration ID, etc.",
        },
        handle: |answer| -> bool { answer.is_true(0.5) },
    },
    contains_full_absolute_numeric_date: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain an explicitly specified numeric calendar date with day, month, and year?"),
        criteria: {
            yes: "12/11/2026, 12-11-26, 2026-11-12, 12112026, 121126, ect.. and either it's a standalone date-related reference or it is in a context where mentioning date-related is appropriate",
            no: "Tomorrow, Monday, December 15, the 15th, every Monday ect.. and even if it a numeric calendar reference but in context where it points to something else, like a number, registration ID, etc.",
        },
    },
    contains_numeric_day_and_month: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a numeric calendar date with a day and month, but no year?"),
        criteria: {
            yes: "12/11, 12-11, 12.11, or 1211 when used as a calendar date",
            no: "12/11/2026 because it includes a year; tomorrow, November 12 because the month is named; or numbers used for something else, such as an ID",
        },
    },
    contains_numeric_month_and_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar date with both month and year written in digits and no linked day?"),
        criteria: {
            yes: "11/2026, 11-2026, 11/26, or 112026 when used as a calendar month and year",
            no: "12/11/2026 because it includes a day; November 2026 because the month is named; '11' as the month and 'twenty twenty-six' as the year because the year is written in words; or numbers used as an ID",
        },
    },
    contains_numeric_month_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar date with a month written in digits, a linked year written in words, and no linked day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "'12' in answer to 'Which month?' and 'twenty twenty-six' in answer to 'Which year?' for the same date",
            no: "12/2026 because the year is written in digits; December twenty twenty-six because the month is named; or '12' and 'twenty twenty-six' when they refer to different dates",
        },
    },
    contains_named_month_numeric_day_and_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written in digits (optionally with an ordinal suffix), and an explicit year?"),
        criteria: {
            yes: "15 December 2026, December 15th, 2026, or the 15th of Dec 2026",
            no: "The fifteenth of December 2026 because the day is written in words; 15/12/2026 because the month is written in digits; December 15 because no year is given; or December 2026 because no day is given",
        },
    },
    contains_named_month_and_numeric_day: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a specific calendar date in natural language with a named month and numeric day, but no year?"),
        criteria: {
            yes: "December 15, Dec 15th, 15 December, or the 15th of Dec",
            no: "December 15, 2026 because a year is given; December 2026 because no day is given; 15/12 because the date is numeric; or a month word used as part of a name, such as 'Jonathan December'",
        },
    },
    contains_named_month_written_ordinal_day_and_numeric_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written as an ordinal word, and a year written in digits and linked to the same date?"),
        criteria: {
            yes: "the fifteenth of December 2026 or December fifteenth, 2026",
            no: "the fifteenth of December twenty twenty-six because the year is written in words; the fifteenth of December because no year is linked; or 15th of December 2026 because the day is written in digits",
        },
    },
    contains_named_month_written_ordinal_day_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written as an ordinal word, and a year written in words and linked to the same date? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "the fifteenth of December twenty twenty-six, or 'the fifteenth of December' followed by 'twenti twnti six' in answer to 'Which year?'",
            no: "the fifteenth of December 2026 because the year is written in digits; the fifteenth of December because no year is linked; or the 15th of December twenty twenty-six because the day is written in digits",
        },
    },
    contains_named_month_and_written_ordinal_day: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month and a day written as an ordinal word, with no explicit year linked to that date?"),
        criteria: {
            yes: "the fifteenth of December or December fifteenth",
            no: "the fifteenth of December 2026 or the fifteenth of December twenty twenty-six because a year is linked; 15th of December because the day is written in digits; or December because no day is given",
        },
    },
    contains_named_month_and_numeric_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a named calendar month with a linked year written in digits and no linked day?"),
        criteria: {
            yes: "December 2026, Dec 2026, or November of 2026",
            no: "December 15, 2026 because a day is linked; December 15 because no year is given; December twenty twenty-six because the year is written in words; or 12/2026 because the month is written in digits",
        },
    },
    contains_named_month_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a named calendar month with a linked year written in words and no linked day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "December twenty twenty-six, or 'December' followed by 'twenti twnti six' in answer to 'Which year?'",
            no: "December 2026 because the year is written in digits; the fifteenth of December twenty twenty-six because a day is linked; or December because no year is linked",
        },
    },
    contains_named_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar month written as a name or abbreviation with no linked day or year?"),
        criteria: {
            yes: "December or in Dec",
            no: "December 15 or December 2026 because another component is linked; '12' in answer to 'Which month?' because the month is written in digits; Jonathan December because it is a name; or last month because no month is explicitly given",
        },
    },
    contains_numeric_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar month written in digits with no linked day or year, where the context identifies the number as a month?"),
        criteria: {
            yes: "'12' in answer to 'Which month?' or 'month 12' in a calendar context",
            no: "December because the month is named; 12/2026 because a year is linked; or '12' in answer to 'Which day of the month?'",
        },
    },
    contains_numeric_year_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar year written in digits with no linked month or day?"),
        criteria: {
            yes: "2026 as a standalone year or in 2026",
            no: "the year twenty twenty-six because the year is written in words; December 2026 because a month is linked; ticket number 2026 because it is an ID; or next year because no year is explicitly given",
        },
    },
    contains_written_year_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar year written in words with no linked month or day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "the year twenty twenty-six or 'twenti twnti six' in answer to 'Which year?' when no month or day is linked",
            no: "2026 because the year is written in digits; December twenty twenty-six because a month is linked; or next year because no year is explicitly given",
        },
    },
    contains_numeric_day_of_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a day of the month written in digits, optionally with an ordinal suffix, with no linked month or year?"),
        criteria: {
            yes: "the 15th or '15' in answer to 'Which day of the month?'",
            no: "on the fifteenth because the day is written in words; December 15 because a month is linked; or 15 days because it is a duration",
        },
    },
    contains_written_ordinal_day_of_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a day of the month written as an ordinal word with no linked month or year?"),
        criteria: {
            yes: "on the fifteenth or 'fifteenth' in answer to 'Which day of the month?'",
            no: "the 15th because the day is written in digits; the fifteenth of December because a month is linked; Monday because it is a weekday; or 'the fifteenth patient' because the ordinal is not a calendar day",
        },
    },
    // place: noul {
    //     instructions: "",
    // },
}

typesafe_sdk::live_typesafe_cases! {
    expect: {
        QuestionKey::contains_date_reference => noul { confidence >= 0.80 },
        QuestionKey::contains_full_absolute_numeric_date => noul { confidence >= 0.80 },
        QuestionKey::contains_numeric_day_and_month => noul { confidence >= 0.80 },
    },
    //positive numeric cases.
    numeric_appointment_date {
        state: json!({ "message": "Book me for 12/11/2026." }),
        expect: {
            QuestionKey::contains_date_reference => noul { yes > 0.85 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
    iso_numeric_appointment_date {
        state: json!({ "message": "Schedule the visit for 2026-11-12." }),
        expect: {
            QuestionKey::contains_date_reference => noul { yes > 0.85 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
    compact_numeric_appointment_date {
        state: json!({ "message": "The appointment is on 12112026." }),
        expect: {
            QuestionKey::contains_date_reference => noul { yes > 0.85 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
        },
    },
    numeric_day_and_month_only {
        state: json!({ "message": "Can we meet on 12/11?" }),
        expect: {
            QuestionKey::contains_date_reference => noul { yes > 0.85 },
            QuestionKey::contains_full_absolute_numeric_date => noul { no > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { yes > 0.80 },
        },
    },
    //false numeric cases.
    registration_id {
        state: json!({ "message": "My registration ID is 12112026." }),
        expect: {
            QuestionKey::contains_date_reference => noul { no > 0.80 },
            QuestionKey::contains_full_absolute_numeric_date => noul { no > 0.85 },
        },
    },
    // TODO: ask specifically a question to target this type of cases, 
    // without mixing prompts. then on drill down pass that variable and when if it is true for those (ambiguous) have additional question to address those.
    phone_number {
        state: json!({ "message": "Call me at 12112026." }),
        expect: {
            QuestionKey::contains_date_reference => noul { no > 0.65 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes < 0.40, no > 0.60 },
        },
    },
    invoice_number {
        state: json!({ "message": "The invoice number is 12-11-2026." }),
        expect: {
            QuestionKey::contains_date_reference => noul { no > 0.75 },
            QuestionKey::contains_full_absolute_numeric_date => noul { no > 0.85 },
        },
    },
    //mixed numeric cases that should return positive.
    appointment_and_registration_id {
        state: json!({ "message": "Book me for 12/11/2026; my registration ID is 12112026." }),
        expect: {
            QuestionKey::contains_date_reference => noul { yes > 0.85 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
    numeric_date_and_other_numbers {
        state: json!({ "message": "I need 2 appointments, preferably on 2026-11-12, and my case number is 7421." }),
        expect: {
            QuestionKey::contains_date_reference => noul { yes > 0.85 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
}
