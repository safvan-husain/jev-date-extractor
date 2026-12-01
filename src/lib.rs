use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use time::{Date, Duration, Month};
use typesafe_sdk::{Answer, Error, Question, SystemOneRequest, TypeSafeClient};

const MODEL: &str = "jev-latest";

const REVIEW_BELOW: f64 = 0.30;
const MAX_LISTED_DATES: usize = 31;
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DateMention {
    Valid(Date),
    Invalid(String),
}

/// Resolve date mentions in the conversation against the supplied reference date.
pub async fn extract_dates(
    client: &TypeSafeClient,
    messages: &[&str],
    today: Date,
) -> Result<Option<Vec<DateMention>>, Error> {
    if messages.iter().all(|message| message.trim().is_empty()) {
        return Ok(None);
    }

    let state = json!({ "messagesInOrder": messages });
    let instructions = "Identify every date or period mentioned in the messages, in message and \
        text order. Include earlier, corrected, rejected, tentative, and example dates. \
        In contrasts and corrections, count both sides, including any date preceded by negation. \
        Count impossible calendar dates as written. Exclude weekday and month words used as \
        parts of personal names or other proper names. Count a weekday qualified by a relative \
        week as one date. Read the wording without calculating \
        or expanding dates. For example, 'next Monday or Wednesday next week' has exactly \
        two dates: 'next Monday' and 'Wednesday next week'. The trailing 'next week' belongs \
        to Wednesday.";
    let criteria = [
        (
            "none",
            "There is no date or period mentioned in the text.",
        ),
        (
            "this_month",
            "The current calendar month is mentioned.",
        ),
        (
            "next_month",
            "The following calendar month is mentioned.",
        ),
        (
            "last_month",
            "The preceding calendar month is mentioned.",
        ),
        (
            "named_month",
            "A named calendar month is mentioned, with or without a year.",
        ),
        (
            "this_week",
            "The current calendar week is mentioned.",
        ),
        (
            "next_week",
            "The following calendar week is mentioned.",
        ),
        (
            "last_week",
            "The preceding calendar week is mentioned.",
        ),
        (
            "range",
            "A continuous inclusive period with an identifiable start date and end date.",
        ),
    ]
    .into_iter()
    .map(|(label, description)| (label.to_owned(), description.into()))
    .chain((1..=MAX_LISTED_DATES).map(|count| {
        (
            count.to_string(),
            format!("Exactly {count} individual temporal date mentions across all messages, counting dates on both sides of a correction and excluding names.").into(),
        )
    }))
    .collect();
    let selection = Question::Choice {
        instructions: instructions.into(),
        criteria,
    };
    let shape = client
        .system_one(
            SystemOneRequest::new(state.clone(), [("selection", selection)]).with_model(MODEL),
        )
        .await?;
    let Some(selection) = read_choice(&shape.answers, "selection").filter(|value| *value != "none")
    else {
        return Ok(None);
    };

    let first_of_month = today.replace_day(1).ok();
    let dates = match selection {
        "this_month" => valid_mentions(month_dates(first_of_month)),
        "next_month" => valid_mentions(month_dates(
            first_of_month.and_then(month_end).and_then(Date::next_day),
        )),
        "last_month" => valid_mentions(month_dates(
            first_of_month
                .and_then(Date::previous_day)
                .and_then(|day| day.replace_day(1).ok()),
        )),
        "this_week" | "next_week" | "last_week" => valid_mentions(week_dates(today, selection)),
        "named_month" => {
            let answers = read_parts(client, state, messages, &["named month"], false).await?;
            match absolute_date(&answers, "0", today, false) {
                Some(DateMention::Valid(date)) => valid_mentions(month_dates(Some(date))),
                mention => mention.map(|mention| vec![mention]),
            }
        }
        "range" => {
            let answers =
                read_parts(client, state, messages, &["start date", "end date"], true).await?;
            let endpoints =
                resolve_date(&answers, "0", today).zip(resolve_date(&answers, "1", today));
            endpoints.and_then(|(start, end)| match (start, end) {
                (DateMention::Valid(start), DateMention::Valid(end)) => {
                    valid_mentions(inclusive_dates(start, end))
                }
                (start, end) => Some(vec![start, end]),
            })
        }
        other => {
            let Some(count) = other
                .parse::<usize>()
                .ok()
                .filter(|count| (1..=MAX_LISTED_DATES).contains(count))
            else {
                return Ok(None);
            };
            let roles: Vec<_> = (1..=count)
                .map(|position| {
                    format!("date mention #{position} of {count}, in message and text order")
                })
                .collect();
            let roles: Vec<_> = roles.iter().map(String::as_str).collect();
            let answers = read_parts(client, state, messages, &roles, true).await?;
            (0..count)
                .map(|index| resolve_date(&answers, &index.to_string(), today))
                .collect()
        }
    };

    Ok(dates.map(|mut dates| {
        dates.sort_unstable();
        dates.dedup();
        dates
    }))
}

fn valid_mentions(dates: Option<Vec<Date>>) -> Option<Vec<DateMention>> {
    dates.map(|dates| dates.into_iter().map(DateMention::Valid).collect())
}

async fn read_parts(
    client: &TypeSafeClient,
    state: Value,
    messages: &[&str],
    roles: &[&str],
    include_day: bool,
) -> Result<BTreeMap<String, Answer>, Error> {
    let number_tokens = messages
        .iter()
        .flat_map(|message| message.split(|character: char| !character.is_ascii_digit()));
    let mut years: BTreeSet<_> = number_tokens
        .clone()
        .filter(|token| token.len() == 4)
        .map(str::to_owned)
        .collect();
    years.extend(["none".to_owned(), "unreadable".to_owned()]);
    let days: BTreeSet<_> = (1..=31)
        .chain(number_tokens.filter_map(|token| token.parse::<u32>().ok()))
        .map(|day| day.to_string())
        .chain(["none".to_owned()])
        .collect();

    let mut questions = BTreeMap::new();
    for (index, role) in roles.iter().enumerate() {
        let mut add = |part: &str, instructions: &str, options: Vec<String>| {
            let instructions = format!(
                "Read {role}. Keep every mention in its original position, including earlier, \
                 corrected, rejected, tentative, and example dates. Skip weekday or month words used \
                 as names. Each position refers to a separate occurrence in the text. For a \
                 correction of the form 'X, not Y', read X at the first position and Y at the \
                 second position. Read the date parts exactly as written, even if they form \
                 an impossible date. Do not calculate or repair them. {instructions}"
            );
            questions.insert(format!("{index}_{part}"), choice(instructions, options));
        };
        add(
            "month",
            "Which calendar month is named or shared by the date list?",
            options(&MONTHS),
        );
        add(
            "year",
            "Which year is written or shared by the date list? Use none if no year is stated, or unreadable if it is stated but has no matching option.",
            years.iter().cloned().collect(),
        );
        if include_day {
            add(
                "mode",
                "How is this date written? If it contains a weekday name used as a date, choose weekday, including with this, next, or last. Choose absolute for a calendar date, or the matching relative day for relative-day words.",
                options(&[
                    "absolute",
                    "today",
                    "tomorrow",
                    "day_after",
                    "yesterday",
                    "weekday",
                ]),
            );
            add(
                "day",
                "Which day number is written? Copy the number even if it is outside the month's bounds. Use none if absent.",
                days.iter().cloned().collect(),
            );
            add(
                "weekday",
                "Copy the weekday at this position in the text. If the mention is negated, copy the weekday inside the negation. Use none if this mention has no weekday.",
                options(&WEEKDAYS),
            );
            add(
                "week",
                "Which week qualifies the weekday? Choose this, next, or last for an explicit qualifier, or none for a bare weekday.",
                options(&["this", "next", "last"]),
            );
        }
    }
    client
        .system_one(SystemOneRequest::new(state, questions).with_model(MODEL))
        .await
        .map(|response| response.answers)
}

fn choice(instructions: impl Into<Value>, options: impl IntoIterator<Item = String>) -> Question {
    Question::Choice {
        instructions: instructions.into(),
        criteria: options
            .into_iter()
            .map(|option| (option, Value::Null))
            .collect(),
    }
}

fn options(labels: &[&str]) -> Vec<String> {
    labels
        .iter()
        .copied()
        .chain(["none"])
        .map(str::to_owned)
        .collect()
}

fn read_choice<'a>(answers: &'a BTreeMap<String, Answer>, key: &str) -> Option<&'a str> {
    match answers.get(key)? {
        Answer::Choice {
            choice, confidence, ..
        } if (REVIEW_BELOW..=1.0).contains(confidence) => Some(choice),
        _ => None,
    }
}

fn part<'a>(answers: &'a BTreeMap<String, Answer>, slot: &str, name: &str) -> Option<&'a str> {
    read_choice(answers, &format!("{slot}_{name}"))
}

fn absolute_date(
    answers: &BTreeMap<String, Answer>,
    slot: &str,
    today: Date,
    include_day: bool,
) -> Option<DateMention> {
    let month = part(answers, slot, "month")?;
    let month = Month::try_from(MONTHS.iter().position(|name| *name == month)? as u8 + 1).ok()?;
    let day = if include_day {
        part(answers, slot, "day")?.parse().ok()?
    } else {
        1
    };
    let year_part = part(answers, slot, "year")?;
    let mut year = if year_part == "none" {
        today.year()
    } else {
        year_part.parse::<i32>().ok()?
    };
    let calendar_date = |year| {
        (1..=9999)
            .contains(&year)
            .then(|| Date::from_calendar_date(year, month, u8::try_from(day).ok()?).ok())
            .flatten()
    };
    if year_part == "none" {
        if let Some(date) = calendar_date(year) {
            let recency_date = if include_day { date } else { month_end(date)? };
            if recency_date < today - Duration::days(31) {
                year += 1;
            }
        }
    }

    Some(calendar_date(year).map_or_else(
        || DateMention::Invalid(format!("invalid-{day:02}-{:02}-{year:04}", u8::from(month))),
        DateMention::Valid,
    ))
}

fn resolve_date(
    answers: &BTreeMap<String, Answer>,
    slot: &str,
    today: Date,
) -> Option<DateMention> {
    match part(answers, slot, "mode")? {
        "absolute" => return absolute_date(answers, slot, today, true),
        "today" => Some(today),
        "tomorrow" => today.next_day(),
        "day_after" => today.checked_add(Duration::days(2)),
        "yesterday" => today.previous_day(),
        "weekday" => {
            let weekday = part(answers, slot, "weekday")?;
            let weekday = WEEKDAYS.iter().position(|name| *name == weekday)? as i64;
            let today_weekday = i64::from(today.weekday().number_days_from_monday());
            let offset = match part(answers, slot, "week")? {
                "this" => weekday - today_weekday,
                "next" => weekday - today_weekday + 7,
                "last" => weekday - today_weekday - 7,
                "none" => (weekday - today_weekday).rem_euclid(7),
                _ => return None,
            };
            today.checked_add(Duration::days(offset))
        }
        _ => None,
    }
    .map(DateMention::Valid)
}

fn week_dates(today: Date, selection: &str) -> Option<Vec<Date>> {
    let offset = match selection {
        "next_week" => 7,
        "last_week" => -7,
        _ => 0,
    };
    let start = today.checked_add(Duration::days(
        offset - i64::from(today.weekday().number_days_from_monday()),
    ))?;
    inclusive_dates(start, start.checked_add(Duration::days(6))?)
}

fn month_dates(first: Option<Date>) -> Option<Vec<Date>> {
    let first = first?;
    inclusive_dates(first, month_end(first)?)
}

fn month_end(first: Date) -> Option<Date> {
    first.replace_day(first.month().length(first.year())).ok()
}

fn inclusive_dates(start: Date, end: Date) -> Option<Vec<Date>> {
    (start <= end).then(|| {
        std::iter::successors(Some(start), |date| date.next_day())
            .take_while(|date| *date <= end)
            .collect()
    })
}
