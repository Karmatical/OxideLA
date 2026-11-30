use anyhow::{Context, Result, ensure};
use core_foundation::{
    base::{CFType, CFTypeRef, TCFType},
    boolean::CFBoolean,
    data::CFData,
    dictionary::{CFDictionary, CFDictionaryRef, CFMutableDictionary},
    string::{CFString, CFStringRef},
};
use std::ptr;

pub(super) const MARKER: &[u8] = b"macos-keychain-v1";
const SERVICE: &str = "Oxide Client Server Login";
const DUPLICATE_ITEM: i32 = -25299;
const ITEM_NOT_FOUND: i32 = -25300;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecClass: CFStringRef;
    static kSecClassGenericPassword: CFStringRef;
    static kSecAttrService: CFStringRef;
    static kSecAttrAccount: CFStringRef;
    static kSecValueData: CFStringRef;
    static kSecReturnData: CFStringRef;
    fn SecItemAdd(attributes: CFDictionaryRef, result: *mut CFTypeRef) -> i32;
    fn SecItemUpdate(query: CFDictionaryRef, attributes: CFDictionaryRef) -> i32;
    fn SecItemCopyMatching(query: CFDictionaryRef, result: *mut CFTypeRef) -> i32;
    fn SecItemDelete(query: CFDictionaryRef) -> i32;
}

fn query(key: &[u8]) -> Result<CFMutableDictionary<CFString, CFType>> {
    let account = CFString::new(std::str::from_utf8(key)?);
    // These framework constants are borrowed CFStrings. The wrappers retain them.
    Ok(unsafe {
        CFMutableDictionary::from_CFType_pairs(&[
            (
                CFString::wrap_under_get_rule(kSecClass),
                CFString::wrap_under_get_rule(kSecClassGenericPassword).as_CFType(),
            ),
            (
                CFString::wrap_under_get_rule(kSecAttrService),
                CFString::new(SERVICE).as_CFType(),
            ),
            (
                CFString::wrap_under_get_rule(kSecAttrAccount),
                account.as_CFType(),
            ),
        ])
    })
}

pub(super) fn seal(bytes: &[u8], key: &[u8]) -> Result<Vec<u8>> {
    let mut attributes = query(key)?;
    let data = CFData::from_buffer(bytes).as_CFType();
    // The dictionary retains both the attribute key and the data until the call returns.
    let value_key = unsafe { CFString::wrap_under_get_rule(kSecValueData) };
    attributes.set(value_key.clone(), data.clone());
    let status = unsafe { SecItemAdd(attributes.as_concrete_TypeRef(), ptr::null_mut()) };
    let status = if status == DUPLICATE_ITEM {
        let query = query(key)?;
        let update = CFDictionary::from_CFType_pairs(&[(value_key, data)]);
        unsafe { SecItemUpdate(query.as_concrete_TypeRef(), update.as_concrete_TypeRef()) }
    } else {
        status
    };
    ensure!(
        status == 0,
        "Could not save password in macOS Keychain (OSStatus {status})"
    );
    Ok(MARKER.to_vec())
}

pub(super) fn open(bytes: &[u8], key: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        bytes == MARKER,
        "Saved password belongs to another storage format"
    );
    let mut query = query(key)?;
    let return_data = unsafe { CFString::wrap_under_get_rule(kSecReturnData) };
    query.set(return_data, CFBoolean::true_value().as_CFType());
    let mut result = ptr::null();
    let status = unsafe { SecItemCopyMatching(query.as_concrete_TypeRef(), &mut result) };
    ensure!(
        status != ITEM_NOT_FOUND,
        "Saved password is missing from macOS Keychain. Enter it again in Auto Login settings"
    );
    ensure!(
        status == 0,
        "Could not read password from macOS Keychain (OSStatus {status})"
    );
    ensure!(!result.is_null(), "macOS Keychain returned no password");
    // CopyMatching transfers one reference. Check the type before accessing the bytes.
    let data = unsafe { CFType::wrap_under_create_rule(result) }
        .downcast_into::<CFData>()
        .context("macOS Keychain returned invalid password data")?;
    ensure!(
        !data.is_empty(),
        "macOS Keychain returned an empty password"
    );
    Ok(data.bytes().to_vec())
}

pub(super) fn remove(key: &str) -> Result<()> {
    let query = query(key.as_bytes())?;
    let status = unsafe { SecItemDelete(query.as_concrete_TypeRef()) };
    ensure!(
        status == 0 || status == ITEM_NOT_FOUND,
        "Could not delete password from macOS Keychain (OSStatus {status})"
    );
    Ok(())
}
