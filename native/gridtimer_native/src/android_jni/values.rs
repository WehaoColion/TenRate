//! JNI conversions shared by the Android entry points.
//! Array elements are local references. Release each before reading the next.
use jni::objects::{
    JBooleanArray, JFloatArray, JIntArray, JLongArray, JObject, JObjectArray, JString,
};
use jni::sys::{
    jboolean, jbooleanArray, jdoubleArray, jint, jintArray, jlong, jlongArray, jobjectArray,
    jstring, JNI_FALSE, JNI_TRUE,
};
use jni::JNIEnv;

pub(crate) fn empty_boolean_array(env: &mut JNIEnv) -> jbooleanArray {
    env.new_boolean_array(0)
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

pub(crate) fn empty_int_array(env: &mut JNIEnv) -> jintArray {
    env.new_int_array(0)
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

pub(crate) fn empty_long_array(env: &mut JNIEnv) -> jlongArray {
    env.new_long_array(0)
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

pub(crate) fn empty_int_array_from_env(env: JNIEnv) -> jintArray {
    int_array_from_slice(env, &[])
}

pub(crate) fn empty_long_array_from_env(env: JNIEnv) -> jlongArray {
    long_array_from_slice(env, &[])
}

pub(crate) fn empty_string_array(env: &mut JNIEnv) -> jobjectArray {
    env.new_object_array(0, "java/lang/String", JObject::null())
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

pub(crate) fn string_array_from_slice(env: &mut JNIEnv, values: &[&str]) -> jobjectArray {
    let result =
        match env.new_object_array(values.len() as i32, "java/lang/String", JObject::null()) {
            Ok(array) => array,
            Err(_) => return std::ptr::null_mut(),
        };
    for (index, value) in values.iter().enumerate() {
        let java_string = match env.new_string(*value) {
            Ok(value) => env.auto_local(value),
            Err(_) => return std::ptr::null_mut(),
        };
        if env
            .set_object_array_element(&result, index as i32, &*java_string)
            .is_err()
        {
            return std::ptr::null_mut();
        }
    }
    result.into_raw()
}

pub(crate) fn string_array_value(
    env: &mut JNIEnv,
    values: &JObjectArray,
    index: i32,
) -> Option<String> {
    let raw = env.get_object_array_element(values, index).ok()?;
    let local = env.auto_local(JString::from(raw));
    string_from_java(env, &local)
}

pub(crate) fn string_array_values(env: &mut JNIEnv, values: &JObjectArray) -> Option<Vec<String>> {
    let value_count = env.get_array_length(values).ok()? as usize;
    let mut result = Vec::with_capacity(value_count);
    for index in 0..value_count {
        result.push(string_array_value(env, values, index as i32)?);
    }
    Some(result)
}

pub(crate) fn new_java_string(env: &mut JNIEnv, value: &str) -> jstring {
    env.new_string(value)
        .map(|java_string| java_string.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

pub(crate) fn string_from_jstring(env: &mut JNIEnv, value: &JString) -> String {
    string_from_java(env, value).unwrap_or_default()
}

pub(crate) fn double_array_from_slice(env: JNIEnv, values: &[f64]) -> jdoubleArray {
    let result = match env.new_double_array(values.len() as i32) {
        Ok(array) => array,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_double_array_region(&result, 0, values).is_err() {
        return std::ptr::null_mut();
    }
    result.into_raw()
}

pub(crate) fn int_array_from_slice(env: JNIEnv, values: &[jint]) -> jintArray {
    let result = match env.new_int_array(values.len() as i32) {
        Ok(array) => array,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_int_array_region(&result, 0, values).is_err() {
        return std::ptr::null_mut();
    }
    result.into_raw()
}

pub(crate) fn long_array_from_slice(env: JNIEnv, values: &[jlong]) -> jlongArray {
    let result = match env.new_long_array(values.len() as i32) {
        Ok(array) => array,
        Err(_) => return std::ptr::null_mut(),
    };
    if env.set_long_array_region(&result, 0, values).is_err() {
        return std::ptr::null_mut();
    }
    result.into_raw()
}

pub(crate) fn string_from_java(env: &mut JNIEnv, value: &JString) -> Option<String> {
    env.get_string(value).ok().map(String::from)
}

pub(crate) fn int_array_values(env: &JNIEnv, values: &JIntArray) -> Option<Vec<jint>> {
    let value_count = env.get_array_length(values).ok()? as usize;
    let mut result = vec![0; value_count];
    if value_count > 0 && env.get_int_array_region(values, 0, &mut result).is_err() {
        return None;
    }
    Some(result)
}

pub(crate) fn long_array_values(env: &JNIEnv, values: &JLongArray) -> Option<Vec<jlong>> {
    let value_count = env.get_array_length(values).ok()? as usize;
    let mut result = vec![0; value_count];
    if value_count > 0 && env.get_long_array_region(values, 0, &mut result).is_err() {
        return None;
    }
    Some(result)
}

pub(crate) fn boolean_array_values(env: &JNIEnv, values: &JBooleanArray) -> Option<Vec<jboolean>> {
    let value_count = env.get_array_length(values).ok()? as usize;
    let mut result = vec![JNI_FALSE; value_count];
    if value_count > 0
        && env
            .get_boolean_array_region(values, 0, &mut result)
            .is_err()
    {
        return None;
    }
    Some(result)
}

pub(crate) fn float_array_values(env: &JNIEnv, values: &JFloatArray) -> Option<Vec<f32>> {
    let value_count = env.get_array_length(values).ok()? as usize;
    let mut result = vec![0.0_f32; value_count];
    if value_count > 0 && env.get_float_array_region(values, 0, &mut result).is_err() {
        return None;
    }
    Some(result)
}

pub(crate) fn boolean_to_jni(value: bool) -> jboolean {
    if value {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}
