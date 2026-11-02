//! Ed25519 key generation and signing through the system frameworks, linked only into the signing tool.

use coffee::sys::{cf::{self, Cf, CFTypeRef}, dyld};
use std::ffi::{CStr, c_void};
use std::ptr;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecAttrKeyType: CFTypeRef;
    static kSecAttrKeySizeInBits: CFTypeRef;
    static kSecAttrKeyClass: CFTypeRef;
    static kSecAttrKeyClassPrivate: CFTypeRef;
    static kSecUseDataProtectionKeychain: CFTypeRef;
    fn SecKeyCreateRandomKey(attributes: CFTypeRef, error: *mut CFTypeRef) -> CFTypeRef;
    fn SecKeyCreateWithData(data: CFTypeRef, attributes: CFTypeRef, error: *mut CFTypeRef) -> CFTypeRef;
    fn SecKeyCopyPublicKey(key: CFTypeRef) -> CFTypeRef;
    fn SecKeyCopyExternalRepresentation(key: CFTypeRef, error: *mut CFTypeRef) -> CFTypeRef;
    fn SecKeyCreateSignature(key: CFTypeRef, algorithm: CFTypeRef, message: CFTypeRef, error: *mut CFTypeRef) -> CFTypeRef;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFBooleanTrue: CFTypeRef;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    fn CFNumberCreate(allocator: CFTypeRef, kind: isize, value: *const c_void) -> CFTypeRef;
    fn CFDictionaryCreate(allocator: CFTypeRef, keys: *const CFTypeRef, values: *const CFTypeRef, count: isize, key_callbacks: *const c_void, value_callbacks: *const c_void) -> CFTypeRef;
}

fn constant(name: &CStr) -> Result<CFTypeRef, String> {
    let address = dyld::symbol(name).ok_or("this macOS does not support Ed25519 signing")?;
    // SAFETY: the symbol is a Security.framework CFStringRef global.
    Ok(unsafe { *(address as *const CFTypeRef) })
}

fn attributes(private: bool) -> Result<Cf, String> {
    let key_type = constant(c"kSecAttrKeyTypeEd25519")?;
    // SAFETY: Security's immortal CF constants are valid dictionary keys and values. No
    // kSecAttrIsPermanent: generated keys never touch the user's keychain.
    unsafe {
        let bits = 256i64;
        let size = Cf::own(CFNumberCreate(ptr::null(), 4, &bits as *const i64 as *const c_void)).ok_or("could not make key size")?;
        let keys = [kSecAttrKeyType, kSecAttrKeySizeInBits, kSecUseDataProtectionKeychain, kSecAttrKeyClass];
        let values = [key_type, size.ptr(), kCFBooleanTrue, kSecAttrKeyClassPrivate];
        let n = if private { 4 } else { 3 };
        Cf::own(CFDictionaryCreate(ptr::null(), keys.as_ptr(), values.as_ptr(), n, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks)).ok_or("could not make signing attributes".into())
    }
}

fn result(value: CFTypeRef, error: CFTypeRef) -> Result<Cf, String> {
    // SAFETY: Create/Copy and CFError out-parameters return owned +1 references.
    unsafe {
        if !error.is_null() { drop(Cf::own(error)); }
        Cf::own(value).ok_or("the Ed25519 operation failed".into())
    }
}

fn exported(key: &Cf) -> Result<Vec<u8>, String> {
    let mut error = ptr::null();
    // SAFETY: key is a live SecKeyRef and error is writable.
    let value = unsafe { SecKeyCopyExternalRepresentation(key.ptr(), &mut error) };
    Ok(cf::data_bytes(&result(value, error)?).to_vec())
}

fn public(key: &Cf) -> Result<[u8; 32], String> {
    // SAFETY: key is a live private SecKey; Copy returns an owned public key.
    let key = result(unsafe { SecKeyCopyPublicKey(key.ptr()) }, ptr::null())?;
    exported(&key)?.try_into().map_err(|_| "the system returned an unexpected public key length".into())
}

pub(crate) fn keygen() -> Result<(Vec<u8>, [u8; 32]), String> {
    let attributes = attributes(false)?;
    let mut error = ptr::null();
    // SAFETY: attributes is live and error is writable; the generated key is not persistent.
    let key = result(unsafe { SecKeyCreateRandomKey(attributes.ptr(), &mut error) }, error)?;
    Ok((exported(&key)?, public(&key)?))
}

pub(crate) fn sign(private: &[u8], body: &[u8]) -> Result<([u8; 64], [u8; 32]), String> {
    let attributes = attributes(true)?;
    let bytes = cf::data(private);
    let mut error = ptr::null();
    // SAFETY: attributes and key bytes are live CF objects; Create returns an owned SecKeyRef.
    let key = result(unsafe { SecKeyCreateWithData(bytes.ptr(), attributes.ptr(), &mut error) }, error)?;
    let algorithm = constant(c"kSecKeyAlgorithmEdDSASignatureMessageCurve25519SHA512")?;
    let message = cf::data(body);
    let mut error = ptr::null();
    // SAFETY: key, algorithm and message are live, and error is writable.
    let signature = result(unsafe { SecKeyCreateSignature(key.ptr(), algorithm, message.ptr(), &mut error) }, error)?;
    let signature = cf::data_bytes(&signature).try_into().map_err(|_| "the system returned an unexpected signature length")?;
    let public = public(&key)?;
    if !coffee::crypto::verify_ed25519(&public, body, &signature) { return Err("signature self-verification failed".into()); }
    Ok((signature, public))
}
