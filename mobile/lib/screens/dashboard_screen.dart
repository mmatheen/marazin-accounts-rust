import 'package:material_ui/material_ui.dart';

import '../src/api.dart';
import '../src/format.dart';
import '../src/models.dart';

class DashboardScreen extends StatefulWidget {
  const DashboardScreen({super.key, required this.client, required this.onUnauthorised});

  final ApiClient client;
  final VoidCallback onUnauthorised;

  @override
  State<DashboardScreen> createState() => _DashboardScreenState();
}

class _DashboardScreenState extends State<DashboardScreen> {
  Dashboard? _dashboard;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      final dashboard = await widget.client.dashboard();
      setState(() {
        _dashboard = dashboard;
        _error = null;
      });
    } on ApiException catch (e) {
      if (e.isUnauthorised) return widget.onUnauthorised();
      setState(() => _error = e.message);
    } catch (_) {
      setState(() => _error = 'Could not reach the server.');
    }
  }

  @override
  Widget build(BuildContext context) {
    final dashboard = _dashboard;
    if (dashboard == null) {
      return Center(
        child: _error == null
            ? const CircularProgressIndicator()
            : TextButton(onPressed: _load, child: Text('$_error Tap to retry.')),
      );
    }

    return RefreshIndicator(
      onRefresh: _load,
      child: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Text('Month to date, as of ${day(dashboard.asOf)}',
              style: Theme.of(context).textTheme.bodySmall),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              _Tile(label: 'Waiting for approval', value: '${dashboard.pendingApprovals}'),
              if (dashboard.collectionsToday != null)
                _Tile(label: 'Collected today', value: lkr(dashboard.collectionsToday)),
              if (dashboard.bankAndCash != null)
                _Tile(label: 'Bank and cash', value: lkr(dashboard.bankAndCash)),
              if (dashboard.outstanding != null)
                _Tile(label: 'Outstanding', value: lkr(dashboard.outstanding)),
            ],
          ),
          const SizedBox(height: 16),
          for (final unit in dashboard.units) _UnitCard(unit: unit),
          if (dashboard.units.isEmpty) const Text('No business units are shared with you.'),
        ],
      ),
    );
  }
}

class _Tile extends StatelessWidget {
  const _Tile({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    return Card.filled(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(label, style: Theme.of(context).textTheme.labelMedium),
            Text(value, style: Theme.of(context).textTheme.titleLarge),
          ],
        ),
      ),
    );
  }
}

class _UnitCard extends StatelessWidget {
  const _UnitCard({required this.unit});

  final UnitMonth unit;

  @override
  Widget build(BuildContext context) {
    final profit = unit.netProfit;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(unit.name, style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 8),
            _line('Revenue', lkr(unit.revenue)),
            _line('Expenses', lkr(unit.expenses)),
            _line('Net profit', lkr(profit),
                color: profit != null && profit < 0 ? Theme.of(context).colorScheme.error : null),
            _line('Collections', lkr(unit.collections)),
          ],
        ),
      ),
    );
  }

  Widget _line(String label, String value, {Color? color}) => Padding(
        padding: const EdgeInsets.symmetric(vertical: 2),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [Text(label), Text(value, style: TextStyle(color: color))],
        ),
      );
}
