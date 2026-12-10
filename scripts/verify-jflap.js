// Java 8 Nashorn driver: invoke JFLAP's actual decoder without requiring a JDK.
// java -Djava.awt.headless=true -cp <jar> jdk.nashorn.tools.Shell <script> -- <exports>
var File = Java.type('java.io.File');
var HashMap = Java.type('java.util.HashMap');
var XMLCodec = Java.type('file.XMLCodec');
var directory = new File(arguments[0]);
var files = directory.listFiles();
if (files === null) throw new Error('Export directory does not exist');
var codec = new XMLCodec();
var count = 0;
var expectedRejections = 0;
for (var i = 0; i < files.length; i++) {
  if (!files[i].getName().endsWith('.jff')) continue;
  var decoded;
  try {
    decoded = codec.decode(files[i], new HashMap());
  } catch (error) {
    if (files[i].getName() === 'eight-tapes.jff' && String(error).indexOf('Valid # of tapes 1-5') >= 0) {
      print(files[i].getName() + ': expected JFLAP rejection (supports 1-5 tapes)');
      expectedRejections++;
      continue;
    }
    throw error;
  }
  if (files[i].getName() === 'eight-tapes.jff') throw new Error('JFLAP unexpectedly accepted eight tapes');
  if (decoded === null) throw new Error('JFLAP returned null for ' + files[i].getName());
  print(files[i].getName() + ': ' + decoded.getClass().getName());
  count++;
}
if (count !== 15 || expectedRejections !== 1) throw new Error('Expected 15 accepted exports and one tape-limit rejection');
print('Decoded ' + count + ' exports with JFLAP 7.1');
print('Expected tape-limit rejections: ' + expectedRejections);
