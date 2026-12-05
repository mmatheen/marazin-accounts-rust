import 'dart:convert';

import 'package:http/http.dart' as http;

import 'models.dart';

/// Raised when the server answers with an error; [message] is safe to show.
class ApiException implements Exception {
  ApiException(this.status, this.message);

  final int status;
  final String message;

  bool get isUnauthorised => status == 401;

  @override
  String toString() => message;
}

/// Talks to the Marazin Accounts REST API under `/api` with a bearer token.
class ApiClient {
  ApiClient({required this.baseUrl, this.token, http.Client? client})
      : _http = client ?? http.Client();

  final String baseUrl;
  String? token;
  final http.Client _http;

  Uri _uri(String path) => Uri.parse('${baseUrl.replaceAll(RegExp(r'/+$'), '')}/api$path');

  Map<String, String> get _headers => {
        'Accept': 'application/json',
        'Content-Type': 'application/json',
        if (token != null) 'Authorization': 'Bearer $token',
      };

  /// Exchanges email and password for a token, which is kept on this client.
  Future<SignedIn> signIn(String email, String password, String deviceName) async {
    final body = await _send('POST', '/tokens', {
      'email': email,
      'password': password,
      'device_name': deviceName,
    });
    final signedIn = SignedIn.fromJson(body as Map<String, dynamic>);
    token = signedIn.token;
    return signedIn;
  }

  Future<Dashboard> dashboard() async =>
      Dashboard.fromJson(await _send('GET', '/dashboard') as Map<String, dynamic>);

  Future<List<ApprovalRequest>> approvals() async {
    final body = await _send('GET', '/approvals') as List<dynamic>;
    return body.map((row) => ApprovalRequest.fromJson(row as Map<String, dynamic>)).toList();
  }

  Future<ApprovalRequest> approve(int id) async => ApprovalRequest.fromJson(
      await _send('POST', '/approvals/$id/approve') as Map<String, dynamic>);

  Future<ApprovalRequest> reject(int id, String reason) async => ApprovalRequest.fromJson(
      await _send('POST', '/approvals/$id/reject', {'reason': reason}) as Map<String, dynamic>);

  /// Registers this phone's push token so approvers are alerted (needs Firebase set up).
  Future<void> registerDevice(String platform, String pushToken) async {
    await _send('POST', '/devices', {'platform': platform, 'push_token': pushToken});
  }

  Future<void> forgetDevice(String pushToken) async {
    await _send('DELETE', '/devices', {'push_token': pushToken});
  }

  Future<Object?> _send(String method, String path, [Map<String, Object?>? body]) async {
    final request = http.Request(method, _uri(path))..headers.addAll(_headers);
    if (body != null) request.body = jsonEncode(body);

    final response = await http.Response.fromStream(await _http.send(request));
    final decoded = response.body.isEmpty ? null : jsonDecode(response.body);

    if (response.statusCode >= 400) {
      throw ApiException(response.statusCode, _errorMessage(response.statusCode, decoded));
    }
    return decoded;
  }

  static String _errorMessage(int status, Object? body) {
    if (body is Map<String, dynamic>) {
      final errors = body['errors'];
      if (errors is Map && errors.isNotEmpty) {
        final first = errors.values.first;
        if (first is List && first.isNotEmpty) return first.first.toString();
        return first.toString();
      }
      if (body['message'] is String) return body['message'] as String;
    }
    return switch (status) {
      401 => 'Please sign in again.',
      403 => 'You do not have permission for this.',
      404 => 'Not found.',
      _ => 'Something went wrong ($status).',
    };
  }
}
