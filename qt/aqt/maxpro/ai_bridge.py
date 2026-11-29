# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Qt side of AI card generation: the settings dialog (key kept in the
local profile only) and the bridge commands used by the bulk add page."""

from __future__ import annotations

import json
import os
from typing import TYPE_CHECKING, Any

from aqt.maxpro import ai, doctext
from aqt.qt import *
from aqt.utils import disable_help_button, getFile, tr

if TYPE_CHECKING:
    from aqt.main import AnkiQt
    from aqt.maxpro.dialogs import MaxproWebDialog

RESULT_JS = "maxproAiResult"
FILE_JS = "maxproAiFile"
CONFIG_JS = "maxproAiConfig"


def current_config(mw: AnkiQt) -> ai.AiConfig:
    return ai.load_config(mw.pm.profile)


def handle(dialog: MaxproWebDialog, cmd: str) -> Any:
    mw = dialog.mw
    if cmd == "config":
        return current_config(mw).public_dict()
    if cmd == "settings":
        AiSettingsDialog(mw, parent=dialog).exec()
        dialog.eval_js_call(CONFIG_JS, current_config(mw).public_dict())
        return None
    if cmd.startswith("generate:"):
        try:
            text = json.loads(cmd[len("generate:") :]).get("text", "")
        except ValueError:
            text = ""
        generate(dialog, text)
        return None
    if cmd == "pickfile":
        pick_file(dialog)
        return None
    return None


def generate(dialog: MaxproWebDialog, text: str) -> None:
    mw = dialog.mw
    cfg = current_config(mw)

    def on_done(fut: Any) -> None:
        try:
            cards = fut.result()
        except ai.AiError as err:
            dialog.eval_js_call(
                RESULT_JS, {"ok": False, "error": tr.maxpro_ai_error(error=str(err))}
            )
            return
        except Exception as err:
            dialog.eval_js_call(
                RESULT_JS, {"ok": False, "error": tr.maxpro_ai_error(error=repr(err))}
            )
            return
        dialog.eval_js_call(RESULT_JS, {"ok": True, "text": cards})

    mw.taskman.run_in_background(
        lambda: ai.generate_cards(text, cfg), on_done, uses_collection=False
    )


def pick_file(dialog: MaxproWebDialog) -> None:
    def on_file(path: str) -> None:
        def on_done(fut: Any) -> None:
            try:
                text = fut.result()
            except (doctext.DocTextError, OSError) as err:
                dialog.eval_js_call(
                    FILE_JS,
                    {"ok": False, "error": tr.maxpro_ai_file_error(error=str(err))},
                )
                return
            dialog.eval_js_call(
                FILE_JS, {"ok": True, "text": text, "name": os.path.basename(path)}
            )

        dialog.mw.taskman.run_in_background(
            lambda: doctext.extract_text(path), on_done, uses_collection=False
        )

    getFile(
        dialog,
        tr.maxpro_ai_pick_file(),
        cb=on_file,  # type: ignore[arg-type]
        filter="PDF / Markdown (*.pdf *.md *.markdown *.txt)",
        key="maxpro-ai",
    )


class AiSettingsDialog(QDialog):
    def __init__(self, mw: AnkiQt, parent: QWidget | None = None) -> None:
        QDialog.__init__(self, parent or mw)
        self.mw = mw
        disable_help_button(self)
        self.setWindowTitle(tr.maxpro_ai_settings_title())
        cfg = current_config(mw)
        layout = QVBoxLayout(self)
        form = QFormLayout()
        self.provider = QComboBox()
        names = {
            ai.PROVIDER_ANTHROPIC: "Anthropic (Claude)",
            ai.PROVIDER_OPENAI: tr.maxpro_ai_provider_openai(),
            ai.PROVIDER_MOCK: tr.maxpro_ai_provider_mock(),
        }
        for key in ai.PROVIDERS:
            self.provider.addItem(names[key], key)
        self.provider.setCurrentIndex(ai.PROVIDERS.index(cfg.provider))
        form.addRow(tr.maxpro_ai_provider(), self.provider)
        self.base_url = QLineEdit(cfg.base_url)
        form.addRow(tr.maxpro_ai_base_url(), self.base_url)
        self.model = QLineEdit(cfg.model)
        form.addRow(tr.maxpro_ai_model(), self.model)
        self.api_key = QLineEdit(cfg.api_key)
        self.api_key.setEchoMode(QLineEdit.EchoMode.Password)
        form.addRow(tr.maxpro_ai_api_key(), self.api_key)
        self.max_cards = QSpinBox()
        self.max_cards.setRange(1, 100)
        self.max_cards.setValue(cfg.max_cards)
        form.addRow(tr.maxpro_ai_max_cards(), self.max_cards)
        self.language = QLineEdit(cfg.language)
        form.addRow(tr.maxpro_ai_language(), self.language)
        layout.addLayout(form)
        note = QLabel(tr.maxpro_ai_key_local())
        note.setWordWrap(True)
        note.setStyleSheet("color: gray;")
        layout.addWidget(note)
        buttons = QDialogButtonBox(
            QDialogButtonBox.StandardButton.Save
            | QDialogButtonBox.StandardButton.Cancel
        )
        qconnect(buttons.accepted, self.accept)
        qconnect(buttons.rejected, self.reject)
        layout.addWidget(buttons)
        qconnect(self.provider.currentIndexChanged, self.update_placeholders)
        self.update_placeholders()
        self.setMinimumWidth(460)

    def update_placeholders(self) -> None:
        base, model = ai.DEFAULTS[self.provider.currentData()]
        self.base_url.setPlaceholderText(base)
        self.model.setPlaceholderText(model)

    def config(self) -> ai.AiConfig:
        return ai.AiConfig(
            provider=self.provider.currentData(),
            base_url=self.base_url.text().strip(),
            model=self.model.text().strip(),
            api_key=self.api_key.text().strip(),
            max_cards=self.max_cards.value(),
            language=self.language.text().strip(),
        )

    def accept(self) -> None:
        ai.save_config(self.mw.pm.profile, self.config())
        QDialog.accept(self)
