import 'dart:io';

import 'package:analyzer/dart/analysis/features.dart';
import 'package:analyzer/dart/analysis/utilities.dart';

/// Times [parseString] over every `.dart` file under a directory.
/// Usage: dart run bench_project.dart <dir> [iterations]
void main(List<String> args) {
  if (args.isEmpty) {
    stderr.writeln('usage: dart run bench_project.dart <dir> [iterations]');
    exitCode = 64;
    return;
  }
  final dir = Directory(args.first);
  final iterations = args.length > 1 ? int.parse(args[1]) : 50;
  if (!dir.existsSync()) {
    stderr.writeln('not found: ${dir.path}');
    exitCode = 66;
    return;
  }
  final files = [
    for (final entity in dir.listSync(recursive: true))
      if (entity is File && entity.path.endsWith('.dart'))
        if (!entity.path.contains('.dart_tool'))
          entity,
  ]..sort((a, b) => a.path.compareTo(b.path));
  if (files.isEmpty) {
    stderr.writeln('no dart files');
    exitCode = 1;
    return;
  }
  final sources = [for (final f in files) f.readAsStringSync()];
  final totalBytes = sources.fold<int>(0, (n, s) => n + s.length);
  final featureSet = FeatureSet.latestLanguageVersion();
  final watch = Stopwatch()..start();
  for (var i = 0; i < iterations; i++) {
    for (var j = 0; j < files.length; j++) {
      parseString(
        content: sources[j],
        path: files[j].path,
        featureSet: featureSet,
        throwIfDiagnostics: false,
      );
    }
  }
  watch.stop();
  final perProject = watch.elapsedMicroseconds / iterations;
  final perFile = perProject / files.length;
  stdout.writeln(
    'parseString_project ${perProject.toStringAsFixed(1)} us/pass '
    '${perFile.toStringAsFixed(1)} us/file '
    '($iterations passes, ${files.length} files, $totalBytes bytes, ${dir.path})',
  );
}