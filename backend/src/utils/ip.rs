use maxminddb::{Reader, geoip2};
use serde_json::{Value, json};
use std::{error::Error, net::IpAddr};

static GEOIP_DB: &[u8] = include_bytes!("../../assets/GeoLite2-City.mmdb");
// static ASN_DB: &[u8] = include_bytes!("../../assets/GeoLite2-ASN.mmdb");

pub fn get_ip_info(ip: &str) -> Result<Value, Box<dyn Error>> {
    let addr = ip.parse::<IpAddr>()?;
    Ok(get_ip_info_from_source(GEOIP_DB, addr)?)
}

fn get_ip_info_from_source(source: &[u8], addr: IpAddr) -> Result<Value, Box<dyn Error>> {
    let reader = Reader::from_source(source)?;
    let result = reader.lookup(addr)?;

    if !result.has_data() {
        return Err(std::io::Error::other("not found").into());
    }
    let city = &result.decode::<geoip2::City>()?.unwrap_or_default();

    Ok(json!({
        "ip_addr":addr.to_string(),
        "continent": city.continent.code,
        "country": city.country.iso_code,
        "location": city.location,
        "city": city.city.names.english,
    }))
}
