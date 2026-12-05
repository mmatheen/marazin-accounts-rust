import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:marazin_mobile/src/api.dart';

void main() {
  test('signing in keeps the token and sends it afterwards', () async {
    final seen = <http.Request>[];
    final client = ApiClient(
      baseUrl: 'https://accounts.test/',
      client: MockClient((request) async {
        seen.add(request);
        if (request.url.path == '/api/tokens') {
          return http.Response(jsonEncode({'token': 'abc', 'user': {'name': 'Owner'}}), 201);
        }
        return http.Response(jsonEncode([]), 200);
      }),
    );

    final signedIn = await client.signIn('owner@test', 'secret', 'phone');
    await client.approvals();

    expect(signedIn.name, 'Owner');
    expect(jsonDecode(seen.first.body), {'email': 'owner@test', 'password': 'secret', 'device_name': 'phone'});
    expect(seen.last.url.toString(), 'https://accounts.test/api/approvals');
    expect(seen.last.headers['Authorization'], 'Bearer abc');
  });

  test('validation errors surface their first message', () async {
    final client = ApiClient(
      baseUrl: 'https://accounts.test',
      client: MockClient((_) async => http.Response(
          jsonEncode({
            'message': 'The given data was invalid.',
            'errors': {
              'email': ['These credentials do not match our records.'],
            },
          }),
          422)),
    );

    expect(
      () => client.signIn('x@test', 'bad', 'phone'),
      throwsA(isA<ApiException>()
          .having((e) => e.message, 'message', 'These credentials do not match our records.')),
    );
  });
}
