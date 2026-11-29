// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

use anki_proto::collection::OpChanges;
use anki_proto::collection::OpChangesWithCount;
use anki_proto::maxpro as pb;

use super::bulk::parse_bulk_text;
use super::bulk::AddBulkNotes;
use super::bulk::BulkItem;
use crate::prelude::*;

impl From<BulkItem> for pb::MaxproBulkItem {
    fn from(item: BulkItem) -> Self {
        pb::MaxproBulkItem {
            kind: item.kind as i32,
            front: item.front,
            back: item.back,
            line: item.line,
        }
    }
}

impl From<pb::MaxproBulkItem> for BulkItem {
    fn from(item: pb::MaxproBulkItem) -> Self {
        BulkItem {
            kind: item.kind(),
            front: item.front,
            back: item.back,
            line: item.line,
        }
    }
}

impl crate::services::MaxproService for Collection {
    fn maxpro_parse_bulk_text(
        &mut self,
        input: pb::MaxproParseBulkTextRequest,
    ) -> Result<pb::MaxproBulkItems> {
        Ok(pb::MaxproBulkItems {
            items: parse_bulk_text(&input.text, input.keep_html)
                .into_iter()
                .map(Into::into)
                .collect(),
        })
    }

    fn maxpro_add_bulk_notes(
        &mut self,
        input: pb::MaxproAddBulkNotesRequest,
    ) -> Result<OpChangesWithCount> {
        let req = AddBulkNotes {
            deck_id: DeckId(input.deck_id),
            basic_notetype_id: NotetypeId(input.basic_notetype_id),
            cloze_notetype_id: (input.cloze_notetype_id != 0)
                .then_some(NotetypeId(input.cloze_notetype_id)),
            items: input.items.into_iter().map(Into::into).collect(),
            tags: input.tags,
        };
        self.maxpro_add_bulk_notes(req).map(Into::into)
    }

    fn maxpro_get_settings(&mut self) -> Result<pb::MaxproSettings> {
        Ok(self.maxpro_settings().into())
    }

    fn maxpro_set_settings(&mut self, input: pb::MaxproSettings) -> Result<OpChanges> {
        self.set_maxpro_settings(input.into()).map(Into::into)
    }

    fn maxpro_record_confidence(&mut self, input: pb::MaxproRecordConfidenceRequest) -> Result<()> {
        self.maxpro_record_confidence(CardId(input.card_id), input.confidence_percent)
    }

    fn maxpro_calibration(
        &mut self,
        input: pb::MaxproCalibrationRequest,
    ) -> Result<pb::MaxproCalibrationResponse> {
        self.maxpro_calibration(&input.search, input.days)
    }

    fn maxpro_get_explanation(
        &mut self,
        input: anki_proto::notes::NoteId,
    ) -> Result<pb::MaxproExplanation> {
        let explanation = self.maxpro_get_explanation(NoteId(input.nid))?;
        Ok(pb::MaxproExplanation {
            note_id: input.nid,
            text: explanation.text,
            stored_in_field: explanation.stored_in_field,
        })
    }

    fn maxpro_set_explanation(&mut self, input: pb::MaxproExplanation) -> Result<OpChanges> {
        self.maxpro_set_explanation(NoteId(input.note_id), &input.text)
            .map(Into::into)
    }

    fn maxpro_session_health(
        &mut self,
        input: pb::MaxproSessionHealthRequest,
    ) -> Result<pb::MaxproSessionHealthResponse> {
        let now = if input.now_millis > 0 {
            TimestampMillis(input.now_millis)
        } else {
            TimestampMillis::now()
        };
        self.maxpro_session_health(
            TimestampMillis(input.session_start_millis),
            TimestampMillis(input.last_break_millis),
            now,
        )
    }

    fn maxpro_exchange_sync_data(
        &mut self,
        input: pb::MaxproExchangeSyncDataRequest,
    ) -> Result<pb::MaxproExchangeSyncDataResponse> {
        let out = self.maxpro_exchange_sync_data(input.write_own)?;
        Ok(pb::MaxproExchangeSyncDataResponse {
            files_read: out.files_read,
            files_written: out.files_written,
            files_removed: out.files_removed,
            confidence_added: out.confidence_added,
            explanations_updated: out.explanations_updated,
        })
    }

    fn maxpro_quality_report(
        &mut self,
        input: pb::MaxproQualityReportRequest,
    ) -> Result<pb::MaxproQualityReportResponse> {
        self.maxpro_quality_report(&input.search, input.limit)
    }

    fn maxpro_quality_action(
        &mut self,
        input: pb::MaxproQualityActionRequest,
    ) -> Result<OpChangesWithCount> {
        let nids: Vec<NoteId> = input.note_ids.iter().copied().map(NoteId).collect();
        match input.action() {
            pb::maxpro_quality_action_request::Action::Tag => {
                self.maxpro_quality_tag(&nids, &input.tag)
            }
            pb::maxpro_quality_action_request::Action::Suspend => {
                self.maxpro_quality_suspend(&nids)
            }
        }
        .map(Into::into)
    }

    fn maxpro_exam_plans(&mut self) -> Result<pb::MaxproExamPlansResponse> {
        Ok(pb::MaxproExamPlansResponse {
            plans: self.maxpro_exam_plans()?,
        })
    }

    fn maxpro_set_exam_target(
        &mut self,
        input: pb::MaxproSetExamTargetRequest,
    ) -> Result<OpChanges> {
        self.maxpro_set_exam_target(DeckId(input.deck_id), &input.date)
            .map(Into::into)
    }

    fn maxpro_apply_exam_plans(&mut self) -> Result<OpChangesWithCount> {
        self.maxpro_apply_exam_plans().map(Into::into)
    }

    fn maxpro_goal_status(&mut self) -> Result<pb::MaxproGoalStatusResponse> {
        self.maxpro_goal_status()
    }
}
