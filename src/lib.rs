use std::mem;
use worker::*;

const MAN_UTD_FEED_URL: &str = "https://www.manutd.com/en/Manchester_United.ics";

fn is_old_trafford(location: &str) -> bool {
    location.trim().to_lowercase().contains("old trafford")
}

#[event(fetch)]
pub async fn main(_: Request, _: Env, _: Context) -> Result<Response> {
    let url = Url::parse(MAN_UTD_FEED_URL)?;

    let upstream_ical = Fetch::Url(url).send().await?.text().await?;

    let mut new_ical = vec![];
    let mut temp_event = vec![];

    let mut in_event = false;
    let mut in_alarm = false;
    let mut is_at_old_trafford = false;

    for line in upstream_ical.lines() {
        let Some(kv_pair) = line.split_once(':') else {
            if !in_event {
                new_ical.push(line);
            } else {
                temp_event.push(line);
            }
            continue;
        };

        match kv_pair {
            ("BEGIN", "VEVENT") => {
                temp_event.push(line);

                in_event = true;
                is_at_old_trafford = false;
            }
            ("END", "VEVENT") => {
                temp_event.push(line);

                let new_events = mem::take(&mut temp_event);
                if is_at_old_trafford {
                    new_ical.extend(new_events);
                }

                in_event = false;
            }
            ("BEGIN", "VALARM") => {
                in_alarm = true;
            }
            ("END", "VALARM") => {
                in_alarm = false;
            }
            ("LOCATION", location) => {
                is_at_old_trafford = is_old_trafford(location);
                temp_event.push(line);
            }
            ("X-WR-CALNAME", _) => {
                new_ical.push("X-WR-CALNAME:Manchester United Men Home Games");
            }
            _ if !in_event => {
                new_ical.push(line);
            }
            _ if !in_alarm => {
                temp_event.push(line);
            }
            _ => {}
        }
    }

    let body = new_ical.join("\r\n");

    let mut resp = Response::ok(body)?;
    let headers = resp.headers_mut();
    headers.set("content-type", "text/calendar; charset=utf-8")?;
    headers.set("cache-control", "public, max-age=900")?;
    Ok(resp)
}
