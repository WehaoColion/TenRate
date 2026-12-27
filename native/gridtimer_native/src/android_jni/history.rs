//! Translate Java arrays once, validating row counts before any selection.
use super::values::*;
use crate::timer_history::{
    history_query_matches, normalize_query, session_summary, Field, Filter,
};
use crate::timer_projection;
use jni::objects::{JClass, JIntArray, JLongArray, JObjectArray, JString};
use jni::sys::{jboolean, jbooleanArray, jint, jintArray, jlong, jlongArray, JNI_TRUE};
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeBatchMatchHistoryQuery(
    mut env: JNIEnv,
    _class: JClass,
    query: JString,
    haystacks: JObjectArray,
) -> jbooleanArray {
    let query: String = match env.get_string(&query) {
        Ok(value) => value.into(),
        Err(_) => return empty_boolean_array(&mut env),
    };
    let keywords = normalize_query(&query);
    let haystack_count = match env.get_array_length(&haystacks) {
        Ok(value) => value,
        Err(_) => return empty_boolean_array(&mut env),
    };
    let result = match env.new_boolean_array(haystack_count) {
        Ok(array) => array,
        Err(_) => return std::ptr::null_mut(),
    };

    let mut matches = Vec::<jboolean>::with_capacity(haystack_count as usize);
    if keywords.is_empty() {
        matches.resize(haystack_count as usize, JNI_TRUE);
    } else {
        for index in 0..haystack_count {
            let haystack = string_array_value(&mut env, &haystacks, index).unwrap_or_default();
            matches.push(boolean_to_jni(history_query_matches(&haystack, &keywords)));
        }
    }

    if env.set_boolean_array_region(&result, 0, &matches).is_err() {
        return std::ptr::null_mut();
    }
    result.into_raw()
}

struct HistoryRows<'a> {
    filter: Filter,
    slots: Vec<i32>,
    categories: JObjectArray<'a>,
    texts: JObjectArray<'a>,
}

impl<'a> HistoryRows<'a> {
    fn read(
        env: &mut JNIEnv,
        query: JString,
        category: JString,
        slot: i32,
        categories: JObjectArray<'a>,
        slots: JIntArray,
        texts: JObjectArray<'a>,
    ) -> Option<Self> {
        let count = env.get_array_length(&texts).ok()?;
        if env.get_array_length(&categories).ok()? != count
            || env.get_array_length(&slots).ok()? != count
        {
            return None;
        }
        Some(Self {
            filter: Filter {
                slot,
                category: string_from_java(env, &category)?,
                keywords: normalize_query(&string_from_java(env, &query)?),
            },
            slots: int_array_values(env, &slots)?,
            categories,
            texts,
        })
    }

    fn indices<'b, 'local>(
        &'b self,
        env: &'b mut JNIEnv<'local>,
    ) -> impl Iterator<Item = usize> + 'b + use<'a, 'b, 'local> {
        self.filter.indices(&self.slots, move |index, field| {
            let values = match field {
                Field::Category => &self.categories,
                Field::Text => &self.texts,
            };
            string_array_value(env, values, index as i32).unwrap_or_default()
        })
    }
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeFilterHistoryArchived(
    mut env: JNIEnv,
    _class: JClass,
    query: JString,
    filter_category_id: JString,
    filter_slot_id: jint,
    category_ids: JObjectArray,
    slot_ids: JIntArray,
    haystacks: JObjectArray,
) -> jintArray {
    let Some(rows) = HistoryRows::read(
        &mut env,
        query,
        filter_category_id,
        filter_slot_id,
        category_ids,
        slot_ids,
        haystacks,
    ) else {
        return empty_int_array(&mut env);
    };
    let matches = rows
        .indices(&mut env)
        .map(|index| index as jint)
        .collect::<Vec<_>>();
    int_array_from_slice(env, &matches)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeFilterHistorySessions(
    mut env: JNIEnv,
    _class: JClass,
    query: JString,
    filter_category_id: JString,
    filter_slot_id: jint,
    category_ids: JObjectArray,
    slot_ids: JIntArray,
    ended_at_epoch_millis: JLongArray,
    duration_millis: JLongArray,
    haystacks: JObjectArray,
    day_start_epoch_millis: jlong,
    next_day_start_epoch_millis: jlong,
    week_window_start_epoch_millis: jlong,
) -> jlongArray {
    let summary = (|| {
        let rows = HistoryRows::read(
            &mut env,
            query,
            filter_category_id,
            filter_slot_id,
            category_ids,
            slot_ids,
            haystacks,
        )?;
        let count = rows.slots.len() as i32;
        if env.get_array_length(&ended_at_epoch_millis).ok()? != count
            || env.get_array_length(&duration_millis).ok()? != count
        {
            return None;
        }
        let ended = long_array_values(&env, &ended_at_epoch_millis)?;
        let durations = long_array_values(&env, &duration_millis)?;
        let indices = rows.indices(&mut env);
        session_summary(
            indices,
            &ended,
            &durations,
            day_start_epoch_millis..next_day_start_epoch_millis,
            week_window_start_epoch_millis,
        )
    })();
    long_array_from_slice(env, summary.as_deref().unwrap_or(&[0, 0]))
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeProjectTimerHistory(
    env: JNIEnv,
    _class: JClass,
    session_slot_ids: JIntArray,
    ended_at: JLongArray,
    durations: JLongArray,
    archived_ids: JIntArray,
    day_start: jlong,
    day_end: jlong,
) -> jlongArray {
    let projection = (|| {
        timer_projection::TimerProjection::build(
            &int_array_values(&env, &session_slot_ids)?,
            &long_array_values(&env, &ended_at)?,
            &long_array_values(&env, &durations)?,
            &int_array_values(&env, &archived_ids)?,
            day_start..day_end,
        )
    })();
    match projection {
        Some(index) => long_array_from_slice(env, &index.encode()),
        None => empty_long_array_from_env(env),
    }
}
