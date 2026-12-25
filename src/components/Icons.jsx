// Inline SVG icon set (24×24 grid, drawn with `currentColor`). Icons are decorative:
// the surrounding button carries the accessible name.

function Svg({ size = 14, strokeWidth = 2, children }) {
    return (
        <svg
            className="icon"
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={strokeWidth}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            focusable="false"
        >
            {children}
        </svg>
    );
}

/** Screen with a small window docked in its corner. */
export function IconWidget(props) {
    return (
        <Svg {...props}>
            <rect x="2" y="4" width="20" height="16" rx="2" />
            <rect x="12" y="12" width="6" height="4" fill="currentColor" />
        </Svg>
    );
}

export function IconPin(props) {
    return (
        <Svg {...props}>
            <path d="M8 3h8l-1 7 4 5H5l4-5z" />
            <path d="M12 15v6" />
        </Svg>
    );
}

export function IconMinimize(props) {
    return (
        <Svg {...props}>
            <path d="M5 12h14" />
        </Svg>
    );
}

export function IconClose(props) {
    return (
        <Svg {...props}>
            <path d="M6 6l12 12M18 6L6 18" />
        </Svg>
    );
}

/** Broom. */
export function IconClean(props) {
    return (
        <Svg {...props}>
            <path d="M20 4l-7 7" />
            <path d="M9 8l7 7-3 6H3v-7z" />
            <path d="M8 21v-4" />
        </Svg>
    );
}

export function IconChevron(props) {
    return (
        <Svg {...props}>
            <path d="M5 9l7 7 7-7" />
        </Svg>
    );
}

/** Gear. */
export function IconSettings(props) {
    return (
        <Svg {...props}>
            <circle cx="12" cy="12" r="7" />
            <circle cx="12" cy="12" r="2" />
            <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.2 2.2M16.9 16.9l2.2 2.2M4.9 19.1l2.2-2.2M16.9 7.1l2.2-2.2" />
        </Svg>
    );
}

/** Horizontal drag grip (2 × 4 dots). */
export function IconGrip(props) {
    return (
        <Svg {...props} strokeWidth={3}>
            <path d="M4 9h.01M9.3 9h.01M14.7 9h.01M20 9h.01M4 15h.01M9.3 15h.01M14.7 15h.01M20 15h.01" />
        </Svg>
    );
}
