import 'package:intl/intl.dart';

final _lkr = NumberFormat('#,##0.00', 'en_US');

String lkr(double? amount) => amount == null ? '–' : 'LKR ${_lkr.format(amount)}';

String day(DateTime date) => DateFormat('d MMM yyyy').format(date);
