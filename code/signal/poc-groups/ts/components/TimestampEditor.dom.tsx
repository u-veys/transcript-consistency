import React, { useMemo } from "react";

export type TimestampEditorProps = {
  timestamp: number;
  onChange: (timestamp: number) => void;
};

export function TimestampEditor({
  timestamp,
  onChange,
}: TimestampEditorProps) {
  const localTimestamp = useMemo(() => {
    return timestamp === 0 ? "" : timestamp.toFixed(0);
  }, [timestamp]);

  return (
    <div style={{ display: 'flex', gap: 8, marginBottom: 6, flexDirection: 'row' }}>
      <label style={{ fontSize: 12 }}>Timestamp:</label>
      <input
        type="text"
        placeholder="Override timestamp"
        value={localTimestamp}
        onChange={e => {
          const text = e.target.value;
          if (!text) {
            onChange?.(0);
            return;
          }
          const parsed = parseInt(text, 10);
          if (isNaN(parsed) || !/\d*/.test(text) || !Number.isSafeInteger(parsed)) {
            onChange?.(timestamp);
          } else {
            onChange?.(parsed);
          }
        }}
      />
    </div>
  );
}
