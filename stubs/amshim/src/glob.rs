#[cfg(windows)]
use crate::com::*;
#[cfg(windows)]
use std::ffi::c_void;

#[cfg(windows)]
const IID_ILANGUAGE_FACTORY: Guid = Guid(0x9b0252ac, 0x0c27, 0x44f8, [0xb7, 0x92, 0x97, 0x93, 0xfb, 0x66, 0xc6, 0x3e]);
#[cfg(windows)]
const IID_ILANGUAGE: Guid = Guid(0xea79a752, 0xf7c2, 0x4265, [0xb1, 0xbd, 0xc4, 0xde, 0xc4, 0xe4, 0xf0, 0x80]);
#[cfg(windows)]
const SLOT_LANGUAGE_TAG: usize = 6;
#[cfg(windows)]
const SLOT_SCRIPT: usize = 9;

pub fn script_of(tag: &str) -> String {
    let parts: Vec<&str> = tag.split(['-', '_']).collect();
    if let Some(s) = parts.iter().skip(1).find(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_alphabetic())) {
        let mut c = s.chars();
        return c.next().unwrap().to_ascii_uppercase().to_string() + &c.as_str().to_ascii_lowercase();
    }
    let lang = parts[0].to_ascii_lowercase();
    let region = parts.get(1).map(|r| r.to_ascii_uppercase()).unwrap_or_default();
    match lang.as_str() {
        "zh" => if matches!(region.as_str(), "TW" | "HK" | "MO") { "Hant" } else { "Hans" },
        "ja" => "Jpan",
        "ko" => "Kore",
        "ru" | "uk" | "be" | "bg" | "mk" | "sr" | "kk" | "ky" | "mn" | "tg" => "Cyrl",
        "ar" | "fa" | "ur" | "ps" | "sd" | "ug" => "Arab",
        "he" | "yi" => "Hebr",
        "el" => "Grek",
        "th" => "Thai",
        "hi" | "mr" | "ne" | "sa" | "kok" => "Deva",
        "bn" | "as" => "Beng",
        "gu" => "Gujr",
        "pa" => "Guru",
        "ta" => "Taml",
        "te" => "Telu",
        "kn" => "Knda",
        "ml" => "Mlym",
        "si" => "Sinh",
        "km" => "Khmr",
        "lo" => "Laoo",
        "my" => "Mymr",
        "ka" => "Geor",
        "hy" => "Armn",
        "am" | "ti" => "Ethi",
        "or" => "Orya",
        _ => "Latn",
    }
    .to_string()
}

#[cfg(windows)]
unsafe extern "system" fn get_script(this: *mut Obj, out: *mut *mut c_void) -> Hr {
    let mut tag = std::ptr::null_mut();
    let hr = slot::<unsafe extern "system" fn(*mut Obj, *mut *mut c_void) -> Hr>(this, SLOT_LANGUAGE_TAG)(this, &mut tag);
    if hr < 0 { return hr; }
    let s = script_of(&hstring_to_string(tag));
    WindowsDeleteString(tag);
    *out = std::mem::ManuallyDrop::new(HString::new(&s)).0;
    S_OK
}

#[cfg(windows)]
pub unsafe fn app_languages_factory(class: *mut c_void) -> *mut Obj {
    const IID_STATICS: Guid = Guid(0x75b40847, 0x0a4c, 0x4a92, [0x95, 0x65, 0xfd, 0x63, 0xc9, 0x5f, 0x7a, 0xed]);
    let fac = wine_factory("windows.globalization.dll", class);
    static PATCH: std::sync::Once = std::sync::Once::new();
    PATCH.call_once(|| {
        let s = if fac.is_null() { std::ptr::null_mut() } else { qi(fac, &IID_STATICS) };
        if s.is_null() { return; }
        patch_vtbl(s, 8, languages_get as *const ());
        patch_vtbl(s, 9, manifest_languages_get as *const ());
        release(s);
    });
    fac
}
#[cfg(windows)]
unsafe extern "system" fn languages_get(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    *out = crate::strvec::new(&current_app_languages());
    S_OK
}
#[cfg(windows)]
pub unsafe fn current_app_languages() -> Vec<String> {
    let mut b = [0u16; 85];
    let n = GetUserDefaultLocaleName(b.as_mut_ptr(), 85).max(1) as usize - 1;
    app_languages(manifest(), &String::from_utf16_lossy(&b[..n]))
}
#[cfg(windows)]
unsafe extern "system" fn manifest_languages_get(_: *mut Obj, out: *mut *mut Obj) -> Hr {
    if out.is_null() { return E_INVALIDARG; }
    *out = crate::strvec::new(manifest());
    S_OK
}
#[cfg(windows)]
unsafe fn manifest() -> &'static [String] {
    static LANGS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    LANGS.get_or_init(|| {
        let mut buf = [0u16; 520];
        let n = GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), 520) as usize;
        let exe = String::from_utf16_lossy(&buf[..n]);
        let dir = exe.rsplit_once('\\').map_or("", |x| x.0).to_string();
        let v = std::fs::read_to_string(format!("{dir}\\AppxManifest.xml")).map(|x| manifest_languages(&x)).unwrap_or_default();
        if v.is_empty() { vec!["en-US".to_string()] } else { v }
    })
}
#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" { fn GetModuleFileNameW(m: *mut c_void, buf: *mut u16, n: u32) -> u32; fn GetUserDefaultLocaleName(b: *mut u16, n: i32) -> i32; }

#[cfg(windows)]
pub unsafe fn factory(class: *mut c_void) -> *mut Obj {
    let fac = wine_factory("windows.globalization.dll", class);
    static PATCH: std::sync::Once = std::sync::Once::new();
    PATCH.call_once(|| {
        let lf = if fac.is_null() { std::ptr::null_mut() } else { qi(fac, &IID_ILANGUAGE_FACTORY) };
        if lf.is_null() { return; }
        let mut lang = std::ptr::null_mut();
        let create = slot::<unsafe extern "system" fn(*mut Obj, *mut c_void, *mut *mut Obj) -> Hr>(lf, 6);
        if create(lf, HString::new("en-US").0, &mut lang) >= 0 && !lang.is_null() {
            let il = qi(lang, &IID_ILANGUAGE);
            if !il.is_null() { patch_vtbl(il, SLOT_SCRIPT, get_script as *const ()); release(il); }
            release(lang);
        }
        release(lf);
    });
    fac
}

pub fn manifest_languages(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in xml.split("<Resource ").skip(1) {
        let Some(v) = part.split("Language=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
        if part.find("Language=\"").zip(part.find('>')).is_some_and(|(a, b)| a > b) { continue; }
        let tag: Vec<String> = v.split('-').enumerate().map(|(i, s)| match (i, s.len()) {
            (0, _) => s.to_ascii_lowercase(),
            (_, 2) => s.to_ascii_uppercase(),
            (_, 4) => s[..1].to_ascii_uppercase() + &s[1..].to_ascii_lowercase(),
            _ => s.to_ascii_lowercase(),
        }).collect();
        let t = tag.join("-");
        if !t.is_empty() && !out.contains(&t) { out.push(t); }
    }
    out
}

pub fn app_languages(manifest: &[String], user: &str) -> Vec<String> {
    let primary = user.split('-').next().unwrap_or("").to_ascii_lowercase();
    let best = manifest.iter().find(|m| m.eq_ignore_ascii_case(user))
        .or_else(|| manifest.iter().find(|m| m.split('-').next().is_some_and(|p| p.eq_ignore_ascii_case(&primary))));
    let mut v: Vec<String> = best.into_iter().cloned().collect();
    if !v.iter().any(|x| x.eq_ignore_ascii_case("en-US")) { v.push("en-US".into()); }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn app_langs() {
        let m: Vec<String> = ["en-US", "fr", "fr-CA", "pt-BR"].iter().map(|s| s.to_string()).collect();
        assert_eq!(super::app_languages(&m, "fr-FR"), ["fr", "en-US"]);
        assert_eq!(super::app_languages(&m, "fr-CA"), ["fr-CA", "en-US"]);
        assert_eq!(super::app_languages(&m, "de-DE"), ["en-US"]);
    }
    #[test]
    fn manifest() {
        let x = r#"<Resources><Resource Language="EN-US" /><Resource Language="ZH-HANT-HK"/><Resource uap:Scale="100"/><Resource Language="fr"/></Resources>"#;
        assert_eq!(super::manifest_languages(x), ["en-US", "zh-Hant-HK", "fr"]);
    }
    #[test]
    fn scripts() {
        for (t, s) in [("en-US", "Latn"), ("zh-Hant-TW", "Hant"), ("zh-TW", "Hant"), ("zh-CN", "Hans"), ("ja", "Jpan"),
                       ("sr-latn-RS", "Latn"), ("el-GR", "Grek"), ("fr_FR", "Latn"), ("ru", "Cyrl")] {
            assert_eq!(super::script_of(t), s, "{t}");
        }
    }
}
