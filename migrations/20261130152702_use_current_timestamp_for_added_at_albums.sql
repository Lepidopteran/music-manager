UPDATE albums 
SET added_at = strftime('%Y-%m-%d %H:%M:%S', added_at);

UPDATE albums 
SET updated_at = strftime('%Y-%m-%d %H:%M:%S', updated_at) 
WHERE updated_at IS NOT NULL;

CREATE TABLE albums_new (
    id TEXT NOT NULL PRIMARY KEY,
    title TEXT NOT NULL,
    artist TEXT DEFAULT NULL,
    artist_sort TEXT DEFAULT NULL,
    artists TEXT DEFAULT NULL,
    artists_sort TEXT DEFAULT NULL,
    original_release_date TEXT DEFAULT NULL,
    label TEXT DEFAULT NULL,
    barcode TEXT DEFAULT NULL,
    release_date TEXT DEFAULT NULL,
    disc_total TEXT DEFAULT NULL,
    musicbrainz_release_id TEXT DEFAULT NULL,
    musicbrainz_release_artist_id TEXT DEFAULT NULL,
    musicbrainz_release_group_id TEXT DEFAULT NULL,
    script TEXT DEFAULT NULL,
    language TEXT DEFAULT NULL,
    replaygain_album_gain TEXT DEFAULT NULL,
    replaygain_album_peak TEXT DEFAULT NULL,
    added_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT NULL
);

INSERT INTO albums_new (
    id, title, artist, artist_sort, artists, artists_sort,
    original_release_date, label, barcode, release_date,
    disc_total, musicbrainz_release_id, musicbrainz_release_artist_id,
    musicbrainz_release_group_id, script, language,
    replaygain_album_gain, replaygain_album_peak,
    added_at, updated_at
)
SELECT 
    id, title, artist, artist_sort, artists, artists_sort,
    original_release_date, label, barcode, release_date,
    disc_total, musicbrainz_release_id, musicbrainz_release_artist_id,
    musicbrainz_release_group_id, script, language,
    replaygain_album_gain, replaygain_album_peak,
    added_at, updated_at
FROM albums;

DROP TABLE albums;
ALTER TABLE albums_new RENAME TO albums;

CREATE INDEX idx_albums_title ON albums(title);
