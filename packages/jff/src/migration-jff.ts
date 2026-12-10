import { parseJFF, type ParseSession } from './parser';
import { parseJFFDocument, serializeJFFDocument, type JFFDocument } from './documents';
import { parseTuringBlockJFF, serializeTuringBlockJFF } from './building-blocks';
import { createIdGenerator as fa } from './parsers/fa';
import { createIdGenerator as pda } from './parsers/pda';
import { createIdGenerator as tm } from './parsers/tm';

export type ExchangeRequest =
  | { action: 'parse' | 'parse-automaton' | 'parse-blocks' | 'round-trip'; xml: string }
  | { action: 'serialize' | 'serialize-blocks'; document: JFFDocument }
  | { action: 'session'; xmls: readonly string[] };

/** Omit absent optional fields without coercing nonfinite numbers or semantic whitespace. */
function snapshot(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(snapshot);
  if (value !== null && typeof value === 'object')
    return Object.fromEntries(
      Object.entries(value)
        .filter(([, v]) => v !== undefined)
        .map(([k, v]) => [k, snapshot(v)]),
    );
  return value;
}
export function evaluateJff(request: ExchangeRequest): unknown {
  const session: ParseSession = { fa: fa(), pda: pda(), tm: tm() };
  switch (request.action) {
    case 'parse':
      return snapshot(parseJFFDocument(request.xml, session));
    case 'parse-automaton':
      return snapshot(parseJFF(request.xml, session));
    case 'parse-blocks':
      return snapshot(parseTuringBlockJFF(request.xml));
    case 'session':
      return snapshot(request.xmls.map((xml) => parseJFF(xml, session)));
    case 'serialize':
      return serializeJFFDocument(request.document);
    case 'serialize-blocks':
      return serializeTuringBlockJFF(request.document as never);
    case 'round-trip': {
      const document = parseJFFDocument(request.xml, session);
      const xml = serializeJFFDocument(document);
      return snapshot({ document, xml, reopened: parseJFFDocument(xml, session) });
    }
  }
}
