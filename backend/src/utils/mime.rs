use std::error::Error;

fn get_mime_form_byte(buf: &[u8]) -> Result<(String, String), Box<dyn Error>> {
    let mime = infer::get(buf).ok_or("parse byte mime error")?;
    Ok((mime.mime_type().to_owned(), mime.extension().to_owned()))
}
