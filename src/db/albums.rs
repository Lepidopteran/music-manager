use sqlx::{query, query_as, query_scalar};
use ts_rs::TS;

use super::*;

#[derive(Serialize, Debug, FromRow, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "Album", export)]
pub struct Album {
    id: String,
    pub title: String,
    pub artist: Option<String>,
    pub artist_sort: Option<String>,
    pub artists: Option<String>,
    pub artists_sort: Option<String>,
    pub original_release_date: Option<String>,
    pub label: Option<String>,
    pub barcode: Option<String>,
    pub release_date: Option<String>,
    pub disc_total: Option<String>,
    pub musicbrainz_release_id: Option<String>,
    pub musicbrainz_release_artist_id: Option<String>,
    pub musicbrainz_release_group_id: Option<String>,
    pub script: Option<String>,
    pub language: Option<String>,
    pub replaygain_album_gain: Option<String>,
    pub replaygain_album_peak: Option<String>,
    #[serde(serialize_with = "time::serde::rfc3339::serialize")]
    #[ts(type = "string")]
    added_at: OffsetDateTime,
    #[serde(serialize_with = "time::serde::rfc3339::option::serialize")]
    #[ts(type = "string")]
    updated_at: Option<OffsetDateTime>,
}

impl Album {
    pub fn new(title: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.to_string(),
            artist: None,
            artist_sort: None,
            artists: None,
            artists_sort: None,
            original_release_date: None,
            label: None,
            barcode: None,
            release_date: None,
            disc_total: None,
            musicbrainz_release_id: None,
            musicbrainz_release_artist_id: None,
            musicbrainz_release_group_id: None,
            script: None,
            language: None,
            replaygain_album_gain: None,
            replaygain_album_peak: None,
            added_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: None,
        }
    }

    pub async fn get_songs(&self, connection: &mut Connection) -> Result<Vec<Song>> {
        Ok(
            query_as!(Song, "SELECT * FROM songs WHERE album_id = ?", self.id)
                .fetch_all(&mut *connection)
                .await?,
        )
    }

    pub async fn insert_to(&self, connection: &mut Connection) -> Result<()> {
        query!(
            r#"
        INSERT INTO results (
            id,
            title,
            artist,
            artist_sort,
            artists,
            artists_sort,
            original_release_date,
            label,
            barcode,
            release_date,
            disc_total,
            musicbrainz_release_id,
            musicbrainz_release_artist_id,
            musicbrainz_release_group_id,
            script,
            language,
            replaygain_album_gain,
            replaygain_album_peak,
            added_at,
            updated_at
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?);"#,
            &self.id
        );
        Ok(())
    }
}

pub async fn get_albums(connection: &mut Connection) -> Result<Vec<Album>> {
    Ok(query_as!(Album, "SELECT * FROM albums")
        .fetch_all(&mut *connection)
        .await?)
}

pub async fn get_album_from_title(connection: &mut Connection, title: &str) -> Result<Album> {
    Ok(
        query_as!(Album, "SELECT * FROM albums WHERE title = ?", title)
            .fetch_one(&mut *connection)
            .await?,
    )
}

pub async fn get_album(connection: &mut Connection, id: &str) -> Result<Album> {
    Ok(query_as!(Album, "SELECT * FROM albums WHERE id = ?", id)
        .fetch_one(&mut *connection)
        .await?)
}
