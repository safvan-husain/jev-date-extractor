mod datetime;
mod date_extraction_methods;

use crate::datetime::DateTime;
use serde_json::{json, Value};
use typesafe_sdk::{NoulCriteria, Question, SystemOneRequest, TypeSafeClient};
use crate::date_extraction_methods::run as select_date_extractors;

pub async fn extract_dates(client: &TypeSafeClient, state: impl Into<Value>, base_date: DateTime) {
    let state = state.into();
    let s = select_date_extractors(client, state.clone()).await;
    let questions = [(
        "is_it",
        Question::Noul {
            instructions: json!("this something I found"),
            criteria: Some(NoulCriteria { yes: Some(json!("")), no: Some(json!("")) }),
        },
    )];
    let request = SystemOneRequest::new(state, questions);


    match client.system_one(request).await {
        Ok(result) => {

        }
        Err(_) => {}
    }
}

/*
Notes:

I can't ask for the count to AI, like how many times distinctive date mentioned.
But I can ask is there mention of date other than this.

when there is too much date mentioned that will be a problem too, but let's discard that problem

when the input state is too much absolute dates dumber, it won't work.

if possible I want to figure out a loop that will resolve all the date into absolute.

maybe do regEx date extraction by asking jev contextual question to find out whether there is something like `patient ID 2026-12-08.` in the state, if no ambiguous things then we can extract using regEx,
when ambiguous found, use Jev to extract date or find out the exact ambiguous, then just remove that from regex extraction.

I could return both chosen and mentioned dates, also on each date how they have referred it, like mentioned absolute, relative, if relative how, ect... and even return accurate (likely) text of how they have mentioned it

This Friday:	Friday of the current week
Next Friday:	Friday of the following week, potentially ambiguous
 */
