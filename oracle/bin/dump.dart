import 'dart:convert';
import 'dart:io';

import 'package:analyzer/dart/analysis/features.dart';
import 'package:analyzer/dart/analysis/utilities.dart';
import 'package:analyzer/dart/ast/ast.dart';
import 'package:analyzer/dart/ast/visitor.dart';

/// Prints `{ kind, start, end }` nodes from `parseString` for one source file.
void main(List<String> args) {
  if (args.length != 1) {
    stderr.writeln('usage: dart run bin/dump.dart <file.dart>');
    exitCode = 64;
    return;
  }
  final path = args.single;
  final content = File(path).readAsStringSync();
  final result = parseString(
    content: content,
    path: path,
    featureSet: FeatureSet.latestLanguageVersion(),
    throwIfDiagnostics: false,
  );
  final nodes = <Map<String, Object>>[];
  result.unit.accept(_Dump(nodes));
  stdout.writeln(
    JsonEncoder.withIndent('  ').convert({
      'length': content.length,
      'diagnostics': [
        for (final error in result.errors)
          {
            'message': error.message,
            'start': error.offset,
            'end': error.offset + error.length,
          },
      ],
      'nodes': nodes,
    }),
  );
}

class _Dump extends GeneralizingAstVisitor<void> {
  _Dump(this.nodes);

  final List<Map<String, Object>> nodes;
  var _depth = 0;

  @override
  void visitNode(AstNode node) {
    final raw = node.runtimeType.toString();
    final kind = raw.endsWith('Impl') ? raw.substring(0, raw.length - 4) : raw;
    nodes.add({
      'kind': kind,
      'start': node.offset,
      'end': node.end,
      'depth': _depth,
    });
    _depth++;
    super.visitNode(node);
    _depth--;
  }
}
