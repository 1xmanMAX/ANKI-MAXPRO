// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

use anki_proto::media::AddMediaFromUrlRequest;
use anki_proto::media::AddMediaFromUrlResponse;
use anki_proto::media::FetchPronunciationsRequest;
use anki_proto::media::FetchPronunciationsResponse;
use anki_proto::media::Pronunciation;

use crate::backend::Backend;
use crate::editor::retrieve_url;
use crate::error;
use crate::pronunciation::download_pronunciation;
use crate::pronunciation::lookup_pronunciation;
use crate::pronunciation::PronunciationQuery;

impl crate::services::BackendMediaService for Backend {
    fn add_media_from_url(
        &self,
        input: AddMediaFromUrlRequest,
    ) -> error::Result<AddMediaFromUrlResponse> {
        let rt = self.runtime_handle();
        let mut guard = self.col.lock().unwrap();
        let col = guard.as_mut().unwrap();
        let media = col.media()?;
        let fut = async move {
            let response = match retrieve_url(&input.url).await {
                Ok((filename, data)) => {
                    media
                        .add_file(&filename, &data)
                        .map(|fname| fname.to_string())?;
                    AddMediaFromUrlResponse {
                        filename: Some(filename),
                        error: None,
                    }
                }
                Err(e) => AddMediaFromUrlResponse {
                    filename: None,
                    error: Some(e.message(col.tr())),
                },
            };
            Ok(response)
        };
        rt.block_on(fut)
    }

    fn fetch_pronunciations(
        &self,
        input: FetchPronunciationsRequest,
    ) -> error::Result<FetchPronunciationsResponse> {
        let rt = self.runtime_handle();
        let client = self.web_client();
        let query = PronunciationQuery {
            word: input.word,
            lang: input.lang,
            max_results: match input.max_results {
                0 => 3,
                n => n as usize,
            },
        };
        let lookup = rt.block_on(lookup_pronunciation(&client, &query))?;
        let mut audio: Vec<Pronunciation> = lookup
            .audio
            .iter()
            .map(|a| Pronunciation {
                url: a.url.clone(),
                mp3_url: a.mp3_url.clone(),
                source_file: a.file_title.clone(),
                source: a.source.as_str().into(),
                license: a.license.clone(),
                author: a.author.clone(),
                page_url: a.page_url.clone(),
                filename: String::new(),
                sound_tag: String::new(),
            })
            .collect();

        if input.add_to_media && !lookup.audio.is_empty() {
            let media = self.with_col(|col| col.media())?;
            for (found, out) in lookup.audio.iter().zip(audio.iter_mut()) {
                // A failed download of one recording shouldn't discard the rest.
                let Ok((name, data)) =
                    rt.block_on(download_pronunciation(&client, found, input.prefer_mp3))
                else {
                    continue;
                };
                let fname = media.add_file(&name, &data)?.to_string();
                out.sound_tag = format!("[sound:{fname}]");
                out.filename = fname;
            }
        }

        Ok(FetchPronunciationsResponse {
            audio,
            ipa: lookup.ipa,
        })
    }
}
