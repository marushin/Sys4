import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { getVersion } from '@tauri-apps/api/app';
import { openUrl } from '@tauri-apps/plugin-opener';
import { useFitWindowToContent } from '../hooks/useWindowBehavior';
import { SHORTCUTS } from '../utils/shortcuts';
import './SettingsPanel.css';

const WINDOW_WIDTH = 260;
// Title bar (36) + main padding (2 × 10) + subpixel safety buffer (2)
const CHROME_HEIGHT = 36 + 20 + 2;
const RELEASES_URL = 'https://github.com/marushin/Sys4/releases';

function AutostartSetting() {
    // null until the backend has reported the current state.
    const [enabled, setEnabled] = useState(null);
    const [saving, setSaving] = useState(false);
    const [error, setError] = useState(null);

    useEffect(() => {
        let cancelled = false;
        invoke('get_autostart')
            .then((value) => !cancelled && setEnabled(value))
            .catch((e) => !cancelled && setError(`상태 확인 실패: ${e}`));
        return () => {
            cancelled = true;
        };
    }, []);

    const toggle = async () => {
        setSaving(true);
        setError(null);
        try {
            setEnabled(await invoke('set_autostart', { enabled: !enabled }));
        } catch (e) {
            setError(`변경 실패: ${e}`);
        } finally {
            setSaving(false);
        }
    };

    return (
        <>
            <div className="settings-row">
                <span id="autostart-label">Windows 시작 시 실행</span>
                <button
                    type="button"
                    role="switch"
                    className="settings-switch"
                    aria-checked={enabled === true}
                    aria-labelledby="autostart-label"
                    disabled={enabled === null || saving}
                    onClick={toggle}
                />
            </div>
            {error && <div className="settings-error" role="alert">{error}</div>}
        </>
    );
}

function SettingsPanel({ onClose }) {
    const containerRef = useRef(null);
    const [version, setVersion] = useState('');

    useFitWindowToContent(containerRef, WINDOW_WIDTH, CHROME_HEIGHT);

    useEffect(() => {
        getVersion().then(setVersion).catch((e) => console.error('Failed to read version:', e));
    }, []);

    const openReleases = () => openUrl(RELEASES_URL).catch((e) => console.error('Failed to open URL:', e));

    return (
        <div className="resource-content" ref={containerRef}>
            <section className="resource-section">
                <h2 className="resource-section-title">설정</h2>
                <AutostartSetting />
            </section>

            <section className="resource-section">
                <h2 className="resource-section-title">단축키</h2>
                <dl className="settings-shortcuts">
                    {SHORTCUTS.map((s) => (
                        <div key={s.id} className="settings-row">
                            <dt>{s.label}</dt>
                            <dd><kbd>{s.keys}</kbd></dd>
                        </div>
                    ))}
                </dl>
            </section>

            <section className="resource-section">
                <h2 className="resource-section-title">정보</h2>
                <div className="settings-row">
                    <span>Sys4 {version && `v${version}`}</span>
                    <button type="button" className="settings-link" onClick={openReleases}>
                        GitHub 릴리스
                    </button>
                </div>
                <div className="settings-copyright">© 2026 ccoon</div>
            </section>

            <button type="button" className="settings-back" onClick={onClose}>
                돌아가기
            </button>
        </div>
    );
}

export default SettingsPanel;
