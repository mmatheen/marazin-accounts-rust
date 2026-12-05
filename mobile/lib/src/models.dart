/// Money arrives from the API as decimal strings; keep it exact until display.
double? _money(Object? value) => switch (value) {
      null => null,
      num n => n.toDouble(),
      String s => double.tryParse(s),
      _ => null,
    };

class SignedIn {
  SignedIn({required this.token, required this.name});

  factory SignedIn.fromJson(Map<String, dynamic> json) => SignedIn(
        token: json['token'] as String,
        name: (json['user'] as Map<String, dynamic>?)?['name'] as String? ?? '',
      );

  final String token;
  final String name;
}

class Dashboard {
  Dashboard({
    required this.asOf,
    required this.pendingApprovals,
    required this.units,
    this.collectionsToday,
    this.bankAndCash,
    this.outstanding,
  });

  factory Dashboard.fromJson(Map<String, dynamic> json) => Dashboard(
        asOf: DateTime.parse(json['as_of'] as String),
        pendingApprovals: json['pending_approvals'] as int,
        units: (json['units'] as List<dynamic>)
            .map((unit) => UnitMonth.fromJson(unit as Map<String, dynamic>))
            .toList(),
        collectionsToday: _money(json['collections_today']),
        bankAndCash: _money(json['bank_and_cash']),
        outstanding: _money(json['outstanding']),
      );

  final DateTime asOf;
  final int pendingApprovals;
  final List<UnitMonth> units;
  final double? collectionsToday;
  final double? bankAndCash;
  final double? outstanding;
}

class UnitMonth {
  UnitMonth({
    required this.code,
    required this.name,
    this.revenue,
    this.expenses,
    this.netProfit,
    this.collections,
  });

  factory UnitMonth.fromJson(Map<String, dynamic> json) => UnitMonth(
        code: json['code'] as String,
        name: json['name'] as String,
        revenue: _money(json['revenue']),
        expenses: _money(json['expenses']),
        netProfit: _money(json['net_profit']),
        collections: _money(json['collections']),
      );

  final String code;
  final String name;
  final double? revenue;
  final double? expenses;
  final double? netProfit;
  final double? collections;
}

class ApprovalRequest {
  ApprovalRequest({
    required this.id,
    required this.transactionType,
    required this.amount,
    required this.summary,
    required this.currentLevel,
    required this.totalLevels,
    required this.status,
    required this.createdAt,
    required this.payload,
  });

  factory ApprovalRequest.fromJson(Map<String, dynamic> json) => ApprovalRequest(
        id: json['id'] as int,
        transactionType: json['transaction_type'] as String,
        amount: _money(json['amount']) ?? 0,
        summary: json['summary'] as String,
        currentLevel: json['current_level'] as int,
        totalLevels: json['total_levels'] as int,
        status: json['status'] as String,
        createdAt: DateTime.parse(json['created_at'] as String).toLocal(),
        payload: json['payload'] is Map<String, dynamic>
            ? json['payload'] as Map<String, dynamic>
            : const {},
      );

  final int id;
  final String transactionType;
  final double amount;
  final String summary;
  final int currentLevel;
  final int totalLevels;
  final String status;
  final DateTime createdAt;
  final Map<String, dynamic> payload;

  /// `expense_claim` → `Expense claim`.
  String get typeLabel {
    final words = transactionType.replaceAll('_', ' ');
    return words.isEmpty ? words : words[0].toUpperCase() + words.substring(1);
  }
}
