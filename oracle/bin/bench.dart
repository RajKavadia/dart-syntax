import 'dart:io';

import 'package:analyzer/dart/analysis/features.dart';
import 'package:analyzer/dart/analysis/utilities.dart';

/// Times `parseString` over the corpus. Prints milliseconds for [iterations].
void main(List<String> args) {
  final iterations = args.isEmpty ? 200 : int.parse(args.first);
  final repo = File(Platform.script.toFilePath()).parent.parent.parent;
  final corpus = Directory(repo.uri.resolve('corpus').toFilePath());
  final sources = [
    for (final entity in corpus.listSync())
      if (entity is File && entity.path.endsWith('.dart'))
        entity.readAsStringSync(),
  ];
  if (sources.isEmpty) {
    stderr.writeln('no corpus files');
    exitCode = 1;
    return;
  }
  final featureSet = FeatureSet.latestLanguageVersion();
  final watch = Stopwatch()..start();
  for (var i = 0; i < iterations; i++) {
    for (final source in sources) {
      parseString(
        content: source,
        featureSet: featureSet,
        throwIfDiagnostics: false,
      );
    }
  }
  watch.stop();
  final perPass =
      watch.elapsedMicroseconds / iterations / sources.length;
  stdout.writeln(
    'parseString ${perPass.toStringAsFixed(1)} us/file '
    '($iterations passes, ${sources.length} files)',
  );
}
