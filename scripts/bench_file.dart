import 'dart:io';

import 'package:analyzer/dart/analysis/features.dart';
import 'package:analyzer/dart/analysis/utilities.dart';

/// Times [parseString] on a single file. Usage: dart run bench_file.dart <path> [iterations]
void main(List<String> args) {
  if (args.isEmpty) {
    stderr.writeln('usage: dart run bench_file.dart <file.dart> [iterations]');
    exitCode = 64;
    return;
  }
  final path = args.first;
  final iterations = args.length > 1 ? int.parse(args[1]) : 200;
  final source = File(path).readAsStringSync();
  final featureSet = FeatureSet.latestLanguageVersion();
  final watch = Stopwatch()..start();
  for (var i = 0; i < iterations; i++) {
    parseString(
      content: source,
      path: path,
      featureSet: featureSet,
      throwIfDiagnostics: false,
    );
  }
  watch.stop();
  final perParse = watch.elapsedMicroseconds / iterations;
  stdout.writeln(
    'parseString ${perParse.toStringAsFixed(1)} us/parse ($iterations iterations, $path)',
  );
}