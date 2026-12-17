CREATE TABLE standard_hours (
 id INTEGER PRIMARY KEY CHECK(id=1),
 start_time INTEGER NOT NULL CHECK(start_time BETWEEN 0 AND 1439),
 end_time INTEGER NOT NULL CHECK(end_time BETWEEN start_time+1 AND 1439),
 pause INTEGER NOT NULL CHECK(pause BETWEEN 0 AND end_time-start_time)
) STRICT;

CREATE TABLE corrections (
 id INTEGER PRIMARY KEY,
 entry_id INTEGER NOT NULL REFERENCES time_entries(id),
 changed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP CHECK(datetime(changed_at) IS changed_at),
 old_start INTEGER NOT NULL CHECK(old_start BETWEEN 0 AND 1439),
 old_end INTEGER NOT NULL CHECK(old_end BETWEEN old_start+1 AND 1439),
 old_pause INTEGER NOT NULL CHECK(old_pause BETWEEN 0 AND old_end-old_start),
 new_start INTEGER NOT NULL CHECK(new_start BETWEEN 0 AND 1439),
 new_end INTEGER NOT NULL CHECK(new_end BETWEEN new_start+1 AND 1439),
 new_pause INTEGER NOT NULL CHECK(new_pause BETWEEN 0 AND new_end-new_start)
) STRICT;
CREATE INDEX corrections_entry ON corrections(entry_id);
CREATE TRIGGER record_correction AFTER UPDATE OF start_time,end_time,break_minutes ON time_entries
WHEN (OLD.start_time,OLD.end_time,OLD.break_minutes) <> (NEW.start_time,NEW.end_time,NEW.break_minutes)
BEGIN
 INSERT INTO corrections(entry_id,old_start,old_end,old_pause,new_start,new_end,new_pause)
 VALUES(OLD.id,OLD.start_time,OLD.end_time,OLD.break_minutes,NEW.start_time,NEW.end_time,NEW.break_minutes);
END;
