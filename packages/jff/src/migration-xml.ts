import {
  escapeXml,
  xmlEntityDecoder,
  xmlNode,
  xmlText,
  xmlNumber,
  checkKeys,
  xmlElements,
  parseLayout,
  serializeLayout,
} from './xml';
export interface XmlRequest {
  action: string;
  value?: unknown;
  context?: string;
  fallback?: string | number;
  allowed?: string[];
}
export function evaluateXml(request: XmlRequest): unknown {
  const context = request.context ?? 'value';
  switch (request.action) {
    case 'escape':
      return escapeXml(request.value as string);
    case 'decode':
      return xmlEntityDecoder.decode(request.value as string);
    case 'version':
      xmlEntityDecoder.setXmlVersion(request.value as string);
      return true;
    case 'node':
      return xmlNode(request.value, context);
    case 'text':
      return xmlText(request.value, context, request.fallback as string | undefined);
    case 'number':
      return xmlNumber(request.value, context, request.fallback as number | undefined);
    case 'keys':
      checkKeys(request.value as Record<string, unknown>, request.allowed ?? [], context);
      return true;
    case 'elements':
      return xmlElements(request.value, context);
    case 'parse-layout':
      return parseLayout(request.value as Record<string, unknown>);
    case 'serialize-layout':
      return serializeLayout(request.value as never);
    default:
      throw new Error('Unknown XML operation');
  }
}
