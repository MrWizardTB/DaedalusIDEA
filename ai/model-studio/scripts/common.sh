# Shared by the model-studio scripts: load studio.env, small helpers.
set -euo pipefail
STUDIO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -f "$STUDIO_DIR/studio.env" ]]; then
    # shellcheck disable=SC1091
    source "$STUDIO_DIR/studio.env"
else
    echo "No studio.env: copy studio.env.example to studio.env and fill it in." >&2
    exit 2
fi
WORK_DIR="${WORK_DIR:-./out}"
case "$WORK_DIR" in /*) ;; *) WORK_DIR="$STUDIO_DIR/$WORK_DIR" ;; esac
mkdir -p "$WORK_DIR"

need() { # need VAR "what it is"
    if [[ -z "${!1:-}" ]]; then
        echo "TODO: set $1 in studio.env ($2)." >&2
        exit 2
    fi
}
need_cmd() {
    command -v "$1" >/dev/null 2>&1 || { echo "Missing tool: $1 ($2)." >&2; exit 2; }
}
