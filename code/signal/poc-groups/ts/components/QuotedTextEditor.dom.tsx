import React, { useMemo } from "react";

export type QuotedTextEditorProps = {
  quotedText: string;
  onChange: (quotedText: string) => void;
};

export function QuotedTextEditor({
  quotedText,
  onChange,
}: QuotedTextEditorProps) {
  const localQuotedText = useMemo(() => {
    return quotedText ?? "";
  }, [quotedText]);

  return (
    <div style={{ display: 'flex', gap: 8, marginBottom: 6, flexDirection: 'row' }}>
      <label style={{ fontSize: 12 }}>Quoted text:</label>
      <input
        type="text"
        placeholder="Override quoted text"
        value={localQuotedText}
        onChange={e => {
          const text = e.target.value;
	  onChange?.(text ?? "");
        }}
      />
    </div>
  );
}
