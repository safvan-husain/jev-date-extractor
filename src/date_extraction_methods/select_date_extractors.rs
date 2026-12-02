use serde_json::{Value, json};
use typesafe_sdk::{
    define_questions, NoulCriteria, Question, SystemOneRequest, TypeSafeClient,
};

pub(crate) async fn select_date_extractors(client: &TypeSafeClient, state: impl Into<Value>) {
    match client.system_one(build_request(state)).await {
        Ok(result) => {
            if result
                .noul(QuestionKey::contains_date_reference.as_str())
                .unwrap()
                .is_true(0.5)
            {}
            if result
                .noul(QuestionKey::contains_full_absolute_numeric_date.as_str())
                .unwrap()
                .is_true(0.5)
            {}
        }
        Err(_) => {}
    }
}


define_questions! {
    contains_date_reference: Question::Noul {
        instructions: json!(
            "Does the message contain any reference to a calendar date, day, or date-related time period?"
        ),
        criteria: Some(NoulCriteria {
            yes: Some(json!(
                "Either it's a standalone date-related reference, or it is in a context where mentioning date-related is appropriate"
            )),
            no: Some(json!(
                "Even if it looks like a date or date-related reference, it is in a context where it points to something else, like a number, registration ID, etc."
            )),
        }),
    },
    contains_full_absolute_numeric_date: Question::Noul {
        instructions: json!(
            "Does the message contain an explicitly specified numeric calendar date with day, month, and year?"
        ),
        criteria: Some(NoulCriteria {
            yes: Some(json!(
                "12/11/2026, 12-11-26, 2026-11-12, 12112026, 121126, ect.. and either it's a standalone date-related reference or it is in a context where mentioning date-related is appropriate"
            )),
            no: Some(json!(
                "Tomorrow, Monday, December 15, the 15th, every Monday ect.. and even if it a numeric calendar reference but in context where it points to something else, like a number, registration ID, etc."
            )),
        }),
    },
    contains_full_absolute_natural_language_date: Question::Noul {
        instructions: json!(
            "Does the message contain a calendar date expressed using a month name, with an explicitly specified day and year?"
        ),
        criteria: Some(NoulCriteria {
            yes: Some(json!(
                "15 December 2026, December 15th 2026, 15th of Dec 2026"
            )),
            no: Some(json!(
                "15/12/2026, December 15, next Monday, every December 15"
            )),
        }),
    },
    contains_named_month_and_numeric_day: Question::Noul {
        instructions: json!(
            "Does the message specify a calendar date with a day and month but without an explicit year?"
        ),
        criteria: Some(NoulCriteria {
            yes: Some(json!("")),
            no: Some(json!("")),
        }),
    },
    place: Question::Noul {
        instructions: json!(""),
        criteria: Some(NoulCriteria {
            yes: Some(json!("")),
            no: Some(json!("")),
        }),
    },
}

fn build_request(state: impl Into<Value>) -> SystemOneRequest {
    SystemOneRequest::new(state, build_questions())
}
