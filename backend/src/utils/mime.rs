use std::error::Error;

pub struct Mime {
    pub mime_type: String,
    pub ext: String,
}

pub fn get_mime_form_byte(buf: &[u8]) -> Result<Mime, Box<dyn Error>> {
    let mime = infer::get(buf).ok_or("parse byte mime error")?;
    Ok(Mime {
        mime_type: mime.mime_type().to_owned(),
        ext: mime.extension().to_owned(),
    })
}
