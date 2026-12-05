import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:marazin_mobile/main.dart';
import 'package:marazin_mobile/src/api.dart';
import 'package:marazin_mobile/src/session.dart';

Map<String, Object?> request({String status = 'pending'}) => {
      'id': 7,
      'transaction_type': 'expense_claim',
      'business_unit_id': 1,
      'amount': '25000.00',
      'subject_type': 'expense_claim',
      'subject_id': 3,
      'summary': 'Laptop repair',
      'payload': {'vendor': 'Abans'},
      'current_level': 1,
      'total_levels': 2,
      'status': status,
      'requested_by': 2,
      'created_at': '2026-12-05T08:00:00Z',
      'updated_at': '2026-12-05T08:00:00Z',
    };

void main() {
  testWidgets('an approver sees the dashboard and approves a request', (tester) async {
    var approved = false;
    final api = ApiClient(
      baseUrl: 'https://accounts.test',
      token: 'abc',
      client: MockClient((http.Request incoming) async {
        final path = incoming.url.path;
        if (path == '/api/dashboard') {
          return http.Response(
              jsonEncode({
                'as_of': '2026-12-05',
                'pending_approvals': approved ? 0 : 1,
                'units': [
                  {
                    'business_unit_id': 1,
                    'code': 'MA',
                    'name': 'Marazin Academy',
                    'revenue': '1200000.00',
                    'expenses': '700000.00',
                    'net_profit': '500000.00',
                    'collections': null,
                  },
                ],
                'collections_today': null,
                'bank_and_cash': null,
                'outstanding': null,
              }),
              200);
        }
        if (path == '/api/approvals') {
          return http.Response(jsonEncode(approved ? [] : [request()]), 200);
        }
        if (path == '/api/approvals/7/approve' && incoming.method == 'POST') {
          approved = true;
          return http.Response(jsonEncode(request(status: 'approved')), 200);
        }
        return http.Response('{}', 404);
      }),
    );

    await tester.pumpWidget(MarazinApp(session: Session(), client: api));
    await tester.pumpAndSettle();

    expect(find.text('Marazin Academy'), findsOneWidget);
    expect(find.text('LKR 500,000.00'), findsOneWidget);

    await tester.tap(find.text('Approvals').last);
    await tester.pumpAndSettle();
    expect(find.text('Laptop repair'), findsOneWidget);

    await tester.tap(find.text('Laptop repair'));
    await tester.pumpAndSettle();
    expect(find.text('Level 1 of 2 · requested 5 Dec 2026'), findsOneWidget);

    await tester.tap(find.text('Approve'));
    await tester.pumpAndSettle();

    expect(approved, isTrue);
    expect(find.text('Nothing is waiting for you.'), findsOneWidget);
  });
}
