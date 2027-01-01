import 'dart:typed_data';

import 'package:flutter/foundation.dart';
import 'package:dawn_ui/src/rust/api/simple.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'providers.provider.g.dart';

@riverpod
Future<Uint8List> texture(Ref ref) async {
  return await genTexture();
}
