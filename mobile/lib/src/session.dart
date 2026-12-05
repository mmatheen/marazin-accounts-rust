import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'api.dart';

/// Keeps the server address and token in the phone's secure storage.
class Session {
  Session({FlutterSecureStorage? storage}) : _storage = storage ?? const FlutterSecureStorage();

  static const defaultServer = String.fromEnvironment(
    'API_BASE_URL',
    defaultValue: 'https://accounts.marazin.lk',
  );

  final FlutterSecureStorage _storage;

  Future<ApiClient?> restore() async {
    final token = await _storage.read(key: 'token');
    final server = await _storage.read(key: 'server');
    if (token == null || server == null) return null;
    return ApiClient(baseUrl: server, token: token);
  }

  Future<void> save(ApiClient client) async {
    await _storage.write(key: 'server', value: client.baseUrl);
    await _storage.write(key: 'token', value: client.token);
  }

  Future<void> clear() => _storage.delete(key: 'token');

  Future<String> lastServer() async => await _storage.read(key: 'server') ?? defaultServer;
}
