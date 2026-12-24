-- Run this stamped query on the paired .pftrace in Perfetto Query (or trace_processor).
-- Bounds are in Android CLOCK_BOOTTIME nanoseconds, rounded OUT by at most 10ms.
-- The exact package/PID must be present. No result below is an Android gate metric.
CREATE TEMP VIEW tr_directory_actual AS
SELECT a.* FROM actual_frame_timeline_slice a JOIN process p ON p.upid=a.upid
WHERE p.name='com.ofairyo.gridtimer' AND p.pid=@PID@
  AND a.ts >= @START@ AND a.ts < @END@ AND a.dur >= 0;
-- Read this first. No owner frames, no position slices, multiple title surfaces,
-- or loss/error affecting these sources means attribution is inconclusive.
SELECT name, idx, value, severity FROM stats
WHERE value>0 AND severity IN ('error','data_loss') ORDER BY severity,name,idx;
SELECT COUNT(*) AS owner_rows, COUNT(DISTINCT surface_frame_token) AS owner_tokens
FROM tr_directory_actual WHERE surface_frame_token>0;
-- Group exact layer names; never interpret the absence of a title-buffer post as
-- failure to move: a compositor transaction can move an already posted buffer.
SELECT layer_name, present_type, on_time_finish, jank_type, COUNT(DISTINCT surface_frame_token) AS tokens
FROM tr_directory_actual WHERE surface_frame_token>0
GROUP BY layer_name, present_type, on_time_finish, jank_type ORDER BY layer_name,tokens DESC;
-- An owner surface frame and a SurfaceFlinger display frame may share a display
-- token. Count each display frame once; never add those two durations/counters.
SELECT s.present_type, s.jank_type, COUNT(DISTINCT s.display_frame_token) AS display_tokens
FROM actual_frame_timeline_slice s JOIN process p ON s.upid=p.upid
WHERE p.name GLOB '*surfaceflinger' AND COALESCE(s.surface_frame_token,0)<=0 AND s.display_frame_token>0 AND
  s.display_frame_token IN (SELECT display_frame_token FROM tr_directory_actual)
  AND s.ts < @END@ AND s.ts+s.dur >= @START@ AND s.dur>=0
GROUP BY s.present_type,s.jank_type ORDER BY display_tokens DESC;
-- HWUI on Android 15/16 emits this scope only when a SurfaceView position or
-- clip changed. It has no layer ID: attribute to the title only after ruling
-- out additional app SurfaceViews. RenderThread work can run on render workers.
SELECT t.name AS thread_name, CASE WHEN s.name GLOB 'DrawFrame*' THEN 'DrawFrame'
  WHEN s.name GLOB 'Choreographer#doFrame*' THEN 'doFrame' ELSE s.name END AS scope, COUNT(*) AS slices
FROM slice s JOIN thread_track k ON s.track_id=k.id JOIN thread t USING (utid)
JOIN process p ON t.upid=p.upid WHERE p.name='com.ofairyo.gridtimer' AND p.pid=@PID@
  AND s.ts >= @START@ AND s.ts < @END@
  AND (s.name='Update SurfaceView position' OR s.name GLOB 'DrawFrame*'
       OR s.name GLOB 'Choreographer#doFrame*')
GROUP BY t.name,scope ORDER BY slices DESC;

-- Temporal overlap is suggestive, not an exclusive or causal join: adjacent
-- frames can overlap while pipelined. Keep original surface tokens per layer.
WITH positions AS (
  SELECT s.ts AS t FROM slice s JOIN thread_track k ON s.track_id=k.id
  JOIN thread th USING (utid) JOIN process p ON th.upid=p.upid
  WHERE s.name='Update SurfaceView position' AND p.pid=@PID@
    AND p.name='com.ofairyo.gridtimer' AND s.ts>=@START@ AND s.ts<@END@
)
SELECT a.layer_name, a.on_time_finish, a.jank_type,
    EXISTS(SELECT 1 FROM positions WHERE t>=a.ts AND t<a.ts+a.dur) AS overlaps_position,
    COUNT(DISTINCT a.surface_frame_token) AS tokens
FROM tr_directory_actual a WHERE a.surface_frame_token>0
GROUP BY a.layer_name,a.on_time_finish,a.jank_type,overlaps_position
ORDER BY a.layer_name,tokens DESC;
