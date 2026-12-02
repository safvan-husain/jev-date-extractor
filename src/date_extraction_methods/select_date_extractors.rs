use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use crate::SelectDateExtractorsError;

pub(crate) async fn select_date_extractors(
    client: &TypeSafeClient,
    state: impl Into<Value>,
) -> Result<(), SelectDateExtractorsError> {
    let QuestionAnswers {
        contains_date_reference,
        contains_full_absolute_numeric_date,
        contains_full_absolute_natural_language_date: _,
        contains_named_month_and_numeric_day: _,
        place: _,
    } = run_questions(client, state)
        .await
        .map_err(SelectDateExtractorsError)?;

    Ok(())
}

define_questions! {
    contains_date_reference: noul {
        instructions: "Does the message contain any reference to a calendar date, day, or date-related time period?",
        criteria: {
            yes: "Either it's a standalone date-related reference, or it is in a context where mentioning date-related is appropriate",
            no: "Even if it looks like a date or date-related reference, it is in a context where it points to something else, like a number, registration ID, etc.",
        },
        handle: |answer| -> bool { answer.is_true(0.5) },
    },
    contains_full_absolute_numeric_date: noul {
        instructions: "Does the message contain an explicitly specified numeric calendar date with day, month, and year?",
        criteria: {
            yes: "12/11/2026, 12-11-26, 2026-11-12, 12112026, 121126, ect.. and either it's a standalone date-related reference or it is in a context where mentioning date-related is appropriate",
            no: "Tomorrow, Monday, December 15, the 15th, every Monday ect.. and even if it a numeric calendar reference but in context where it points to something else, like a number, registration ID, etc.",
        },
    },
    contains_full_absolute_natural_language_date: noul {
        instructions: "Does the message contain a calendar date expressed using a month name, with an explicitly specified day and year?",
        criteria: {
            yes: "15 December 2026, December 15th 2026, 15th of Dec 2026",
            no: "15/12/2026, December 15, next Monday, every December 15",
        },
    },
    contains_named_month_and_numeric_day: noul {
        instructions: "Does the message specify a calendar date with a day and month but without an explicit year?",
    },
    place: noul {
        instructions: "",
    },
}
