use serde::{Deserialize, Deserializer, de::Error};
use time::{Date, macros::format_description};

pub(crate) fn date<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Date>, D::Error> {
    match Option::<String>::deserialize(deserializer)? {
        Some(text) if !text.is_empty() => {
            Date::parse(&text, format_description!("[year]-[month]-[day]"))
                .map(Some)
                .map_err(D::Error::custom)
        }
        _ => Ok(None),
    }
}

pub(crate) fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

pub(crate) fn count<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Value {
        Number(u64),
        Text(String),
    }

    match Option::<Value>::deserialize(deserializer)? {
        Some(Value::Number(number)) => Ok(number),
        Some(Value::Text(text)) if !text.is_empty() => text.parse().map_err(D::Error::custom),
        _ => Ok(0),
    }
}

pub(crate) fn string_or_number<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Value {
        Number(serde_json::Number),
        Text(String),
    }

    Ok(match Value::deserialize(deserializer)? {
        Value::Number(number) => number.to_string(),
        Value::Text(text) => text,
    })
}
