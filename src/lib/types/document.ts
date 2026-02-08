export interface DocumentMetadata {
  title: string;
  authors: string[];
  creator: string;
  created_at: string;
  modified_at: string;
  word_count: number;
  character_count: number;
}

export interface DocDefaults {
  fontFamily: string;
  fontSize: string;
  color: string;
  lineHeight: number;
}

export interface StyleDef {
  name: string;
  extends?: string;
  fontFamily?: string;
  fontSize?: string;
  color?: string;
  lineHeight?: number;
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
  strikethrough?: boolean;
  textAlign?: string;
  marginLeft?: string;
  marginRight?: string;
  textIndent?: string;
  spaceBefore?: string;
  spaceAfter?: string;
  letterSpacing?: string;
  textTransform?: string;
  lineSpacing?: string;
  fontStyle?: string;
}

export interface DocumentResponse {
  content: Record<string, unknown>;
  metadata: DocumentMetadata;
  file_path: string;
  doc_defaults: DocDefaults;
  styles: StyleDef[];
}

export interface SaveRequest {
  content: Record<string, unknown>;
  file_path: string;
  title: string;
  authors: string[];
  word_count: number;
  character_count: number;
  doc_defaults: DocDefaults;
  styles: StyleDef[];
}
