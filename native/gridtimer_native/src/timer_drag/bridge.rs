//! JNI argument decoding and result encoding for timer board gestures.
use super::*;
use crate::android_jni::values::{
    empty_int_array_from_env, float_array_values, int_array_from_slice, int_array_values,
    long_array_from_slice,
};
use jni::objects::{JClass, JFloatArray, JIntArray};
use jni::sys::{jboolean, jfloat, jint, jintArray, jlong, jlongArray, JNI_FALSE};
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeResolveTimerSlotDropTargetId(
    env: JNIEnv,
    _class: JClass,
    slot_ids: JIntArray,
    candidate_bounds: JFloatArray,
    candidate_translations: JFloatArray,
    dragged_bounds: JFloatArray,
    pointer_position: JFloatArray,
    dragged_center: JFloatArray,
    excluded_slot_id: jint,
) -> jint {
    let slot_id_values = match int_array_values(&env, &slot_ids) {
        Some(values) if !values.is_empty() => values,
        _ => return -1,
    };
    let candidate_bounds = match float_array_values(&env, &candidate_bounds) {
        Some(values) => values,
        None => return -1,
    };
    let candidate_translations = match float_array_values(&env, &candidate_translations) {
        Some(values) => values,
        None => return -1,
    };
    let dragged_bounds = match float_array_values(&env, &dragged_bounds)
        .and_then(|values| NativeRect::from_slice(&values))
    {
        Some(values) => values,
        None => return -1,
    };
    let pointer_position = match float_array_values(&env, &pointer_position)
        .and_then(|values| NativePoint::from_slice(&values))
    {
        Some(values) => values,
        None => return -1,
    };
    let dragged_center = match float_array_values(&env, &dragged_center)
        .and_then(|values| NativePoint::from_slice(&values))
    {
        Some(values) => values,
        None => return -1,
    };

    if candidate_bounds.len() != slot_id_values.len().saturating_mul(4)
        || candidate_translations.len() != slot_id_values.len().saturating_mul(2)
    {
        return -1;
    }

    let candidates = slot_id_values
        .iter()
        .enumerate()
        .filter_map(|(index, slot_id)| {
            let bounds_offset = index * 4;
            let translation_offset = index * 2;
            let bounds =
                NativeRect::from_slice(&candidate_bounds[bounds_offset..bounds_offset + 4])?;
            let translation = NativePoint::from_slice(
                &candidate_translations[translation_offset..translation_offset + 2],
            )?;
            Some(TimerSlotDropTargetCandidate {
                slot_id: *slot_id,
                bounds: bounds.translated_by(translation),
            })
        })
        .collect::<Vec<_>>();

    if candidates.len() != slot_id_values.len() {
        return -1;
    }

    resolve_timer_slot_drop_target_id(
        candidates,
        dragged_bounds,
        pointer_position,
        dragged_center,
        excluded_slot_id,
    )
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeResolveTimerSlotInsertIndex(
    env: JNIEnv,
    _class: JClass,
    slot_indices: JIntArray,
    candidate_bounds: JFloatArray,
    current_insert_index: jint,
    dragged_center_x: jfloat,
    dragged_center_y: jfloat,
    auto_scrolling: jboolean,
    now_uptime_ms: jlong,
    last_switch_uptime_ms: jlong,
    minimum_hysteresis_px: jfloat,
) -> jint {
    let slot_indices = match int_array_values(&env, &slot_indices) {
        Some(values) if !values.is_empty() => values,
        _ => return current_insert_index,
    };
    let candidate_bounds = match float_array_values(&env, &candidate_bounds) {
        Some(values) if values.len() == slot_indices.len().saturating_mul(4) => values,
        _ => return current_insert_index,
    };
    let candidates = slot_indices
        .iter()
        .zip(candidate_bounds.chunks_exact(4))
        .map(|(&slot_index, b)| TimerSlotInsertCandidate {
            slot_index,
            bounds: NativeRect {
                left: b[0],
                top: b[1],
                right: b[2],
                bottom: b[3],
            },
        });
    resolve_timer_slot_insert_index(
        candidates,
        current_insert_index,
        NativePoint {
            x: dragged_center_x,
            y: dragged_center_y,
        },
        auto_scrolling != JNI_FALSE,
        now_uptime_ms,
        last_switch_uptime_ms,
        minimum_hysteresis_px,
    )
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeStabilizeTimerSlotInsertIndex(
    env: JNIEnv,
    _class: JClass,
    current_insert_index: jint,
    raw_insert_index: jint,
    pending_insert_index: jint,
    pending_insert_index_since_uptime_ms: jlong,
    now_uptime_ms: jlong,
    hold_millis: jlong,
) -> jlongArray {
    let result = stabilize_timer_slot_insert_index(
        current_insert_index,
        raw_insert_index,
        if pending_insert_index >= 0 {
            Some(pending_insert_index)
        } else {
            None
        },
        pending_insert_index_since_uptime_ms,
        now_uptime_ms,
        hold_millis,
    );
    long_array_from_slice(
        env,
        &[
            result.insert_index as jlong,
            result.pending_insert_index.unwrap_or(-1) as jlong,
            result.pending_insert_index_since_uptime_ms,
        ],
    )
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeReorderTimerSlotIds(
    env: JNIEnv,
    _class: JClass,
    base_slot_order: JIntArray,
    dragged_slot_id: jint,
    insert_index: jint,
) -> jintArray {
    let mut base_slot_order = match int_array_values(&env, &base_slot_order) {
        Some(values) => values,
        None => return empty_int_array_from_env(env),
    };
    reorder_timer_slot_ids(&mut base_slot_order, dragged_slot_id, insert_index);
    int_array_from_slice(env, &base_slot_order)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeTimerSlotDisplacementTargetPairs(
    env: JNIEnv,
    _class: JClass,
    display_slot_order: JIntArray,
    preview_slot_order: JIntArray,
    dragged_slot_id: jint,
) -> jintArray {
    let display_slot_order = match int_array_values(&env, &display_slot_order) {
        Some(values) => values,
        None => return empty_int_array_from_env(env),
    };
    let preview_slot_order = match int_array_values(&env, &preview_slot_order) {
        Some(values) => values,
        None => return empty_int_array_from_env(env),
    };
    let pairs = timer_slot_displacement_target_pairs(
        &display_slot_order,
        &preview_slot_order,
        dragged_slot_id,
    );
    int_array_from_slice(env, &pairs)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeTimerTileAutoScrollStep(
    _env: JNIEnv,
    _class: JClass,
    overscroll: jfloat,
    edge_size_px: jfloat,
) -> jfloat {
    timer_tile_auto_scroll_step(overscroll, edge_size_px)
}
