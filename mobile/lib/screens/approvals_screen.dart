import 'package:material_ui/material_ui.dart';

import '../src/api.dart';
import '../src/format.dart';
import '../src/models.dart';
import 'approval_screen.dart';

/// Requests waiting on the signed-in user at their level.
class ApprovalsScreen extends StatefulWidget {
  const ApprovalsScreen({super.key, required this.client, required this.onUnauthorised});

  final ApiClient client;
  final VoidCallback onUnauthorised;

  @override
  State<ApprovalsScreen> createState() => _ApprovalsScreenState();
}

class _ApprovalsScreenState extends State<ApprovalsScreen> {
  List<ApprovalRequest>? _requests;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      final requests = await widget.client.approvals();
      setState(() {
        _requests = requests;
        _error = null;
      });
    } on ApiException catch (e) {
      if (e.isUnauthorised) return widget.onUnauthorised();
      setState(() => _error = e.message);
    } catch (_) {
      setState(() => _error = 'Could not reach the server.');
    }
  }

  Future<void> _open(ApprovalRequest request) async {
    final decided = await Navigator.of(context).push<bool>(MaterialPageRoute(
      builder: (_) => ApprovalScreen(client: widget.client, request: request),
    ));
    if (decided == true) _load();
  }

  @override
  Widget build(BuildContext context) {
    final requests = _requests;
    if (requests == null) {
      return Center(
        child: _error == null
            ? const CircularProgressIndicator()
            : TextButton(onPressed: _load, child: Text('$_error Tap to retry.')),
      );
    }

    return RefreshIndicator(
      onRefresh: _load,
      child: requests.isEmpty
          ? ListView(children: const [
              Padding(
                padding: EdgeInsets.all(32),
                child: Center(child: Text('Nothing is waiting for you.')),
              ),
            ])
          : ListView.separated(
              itemCount: requests.length,
              separatorBuilder: (_, _) => const Divider(height: 1),
              itemBuilder: (context, index) {
                final request = requests[index];
                return ListTile(
                  title: Text(request.summary),
                  subtitle: Text('${request.typeLabel} · ${day(request.createdAt)}'),
                  trailing: Text(lkr(request.amount)),
                  onTap: () => _open(request),
                );
              },
            ),
    );
  }
}
