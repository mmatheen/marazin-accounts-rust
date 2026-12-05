import 'package:material_ui/material_ui.dart';

import '../src/api.dart';
import '../src/format.dart';
import '../src/models.dart';

/// One request with approve and reject. Pops `true` once decided.
class ApprovalScreen extends StatefulWidget {
  const ApprovalScreen({super.key, required this.client, required this.request});

  final ApiClient client;
  final ApprovalRequest request;

  @override
  State<ApprovalScreen> createState() => _ApprovalScreenState();
}

class _ApprovalScreenState extends State<ApprovalScreen> {
  bool _busy = false;

  Future<void> _decide(Future<ApprovalRequest> Function() decision, String done) async {
    setState(() => _busy = true);
    final messenger = ScaffoldMessenger.of(context);
    final navigator = Navigator.of(context);
    try {
      await decision();
      messenger.showSnackBar(SnackBar(content: Text(done)));
      navigator.pop(true);
    } on ApiException catch (e) {
      messenger.showSnackBar(SnackBar(content: Text(e.message)));
      setState(() => _busy = false);
    }
  }

  Future<void> _reject() async {
    final reason = await showDialog<String>(context: context, builder: (_) => const _ReasonDialog());
    if (reason == null || reason.trim().isEmpty) return;
    await _decide(() => widget.client.reject(widget.request.id, reason.trim()), 'Rejected.');
  }

  @override
  Widget build(BuildContext context) {
    final request = widget.request;
    final text = Theme.of(context).textTheme;
    return Scaffold(
      appBar: AppBar(title: Text(request.typeLabel)),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Text(request.summary, style: text.titleLarge),
          const SizedBox(height: 8),
          Text(lkr(request.amount), style: text.headlineSmall),
          const SizedBox(height: 8),
          Text('Level ${request.currentLevel} of ${request.totalLevels} · '
              'requested ${day(request.createdAt)}'),
          const Divider(height: 32),
          for (final entry in request.payload.entries)
            if (entry.value is! Map && entry.value is! List)
              ListTile(
                dense: true,
                contentPadding: EdgeInsets.zero,
                title: Text(entry.key.replaceAll('_', ' ')),
                trailing: Text('${entry.value}'),
              ),
        ],
      ),
      bottomNavigationBar: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Row(
            children: [
              Expanded(
                child: OutlinedButton(
                  onPressed: _busy ? null : _reject,
                  child: const Text('Reject'),
                ),
              ),
              const SizedBox(width: 16),
              Expanded(
                child: FilledButton(
                  onPressed: _busy
                      ? null
                      : () => _decide(() => widget.client.approve(request.id), 'Approved.'),
                  child: const Text('Approve'),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _ReasonDialog extends StatefulWidget {
  const _ReasonDialog();

  @override
  State<_ReasonDialog> createState() => _ReasonDialogState();
}

class _ReasonDialogState extends State<_ReasonDialog> {
  final _reason = TextEditingController();

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('Reason for rejecting'),
      content: TextField(
        key: const Key('reason'),
        controller: _reason,
        autofocus: true,
        maxLines: 3,
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: const Text('Cancel')),
        FilledButton(
          onPressed: () => Navigator.pop(context, _reason.text),
          child: const Text('Reject'),
        ),
      ],
    );
  }
}
